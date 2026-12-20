pub(crate) mod primitive;
pub(crate) mod query;
mod raster;

#[cfg(test)]
mod test;

use crate::id::helpers::Side;
use crate::query::{
    SafeValue, merge_policy::MergePolicy, query_iter::QueryIter, traits::UnaryOperator,
};
use crate::{Error, FlexId, QueryError, RangeId, SpatialIdMap, ZoomLevel};
use alloc::vec;
use alloc::vec::Vec;
use core::convert::TryFrom;
use core::marker::PhantomData;
use core::ops::{Add, Div, Mul, Rem, Sub};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FalloffAxis {
    F,
    X,
    Y,
}

impl FalloffAxis {
    /// `radius` がズーム `z` でのこの軸の範囲に収まるか検証する。
    pub(crate) fn check_radius(self, z: ZoomLevel, radius: u32) -> Result<(), Error> {
        let max = match self {
            Self::F => z.f_max() as u32,
            Self::X | Self::Y => z.xy_max(),
        };
        if radius > max {
            return Err(
                QueryError::InvalidParameter("falloff の半径が軸の範囲を超えている").into(),
            );
        }
        Ok(())
    }
}

/// [`Query::falloff_f`](crate::query::Query::falloff_f) などで、距離 `d` に応じて値を減らす割合。半径を `r` とする。
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub enum FalloffPattern {
    /// `(r - d) / r`。距離に比例して減る。
    #[default]
    Linear,
    /// `1 - (d / r)²`。近くではゆっくり、遠くで急に減る。
    QuadraticIn,
    /// `((r - d) / r)²`。近くで急に、遠くではゆっくり減る。
    QuadraticOut,
}

pub(crate) enum Attenuator<V> {
    Linear { radius: V },
    QuadraticIn { r_sq: V },
    QuadraticOut { radius: V, r_sq: V },
}

impl<V> Attenuator<V>
where
    V: Add<Output = V>
        + Sub<Output = V>
        + Mul<Output = V>
        + Div<Output = V>
        + Rem<Output = V>
        + TryFrom<u64>
        + Clone,
{
    pub fn new(radius: u32, pattern: FalloffPattern) -> Result<Self, Error> {
        let too_large = || {
            Error::from(QueryError::InvalidParameter(
                "falloff の半径が値の型に収まらない",
            ))
        };
        let to_v = |n: u64| V::try_from(n).map_err(|_| too_large());
        // `V` の乗算で確かめるとあふれたときに panic するので、u64 で2乗してから変換して確かめる
        let sq = |n: u64| n.checked_mul(n).ok_or_else(too_large);
        let radius = u64::from(radius);
        // `attenuate` の途中の積は分母の2乗を超えないので、それが `V` に収まれば途中であふれない
        Ok(match pattern {
            FalloffPattern::Linear => {
                to_v(sq(radius)?)?;
                Self::Linear {
                    radius: to_v(radius)?,
                }
            }
            FalloffPattern::QuadraticIn => {
                to_v(sq(sq(radius)?)?)?;
                Self::QuadraticIn {
                    r_sq: to_v(sq(radius)?)?,
                }
            }
            FalloffPattern::QuadraticOut => {
                to_v(sq(sq(radius)?)?)?;
                Self::QuadraticOut {
                    radius: to_v(radius)?,
                    r_sq: to_v(sq(radius)?)?,
                }
            }
        })
    }

    /// `value * num / den` を、途中の積が `value` と `den` の2乗を超えないように求める。
    #[inline(always)]
    pub fn attenuate(&self, value: &V, distance: u32) -> V {
        let d = V::try_from(u64::from(distance)).unwrap_or_else(|_| unreachable!("距離は半径以下"));
        let (num, den) = match self {
            Self::Linear { radius } => (radius.clone() - d, radius),
            Self::QuadraticIn { r_sq } => (r_sq.clone() - d.clone() * d, r_sq),
            Self::QuadraticOut { radius, r_sq } => {
                let r_minus_d = radius.clone() - d;
                (r_minus_d.clone() * r_minus_d, r_sq)
            }
        };
        // value = q * den + rem と分けると、num <= den なので q * num は value を、rem * num は den の2乗を超えない。
        // 整数の切り捨ても value * num / den と一致する
        let rem = value.clone() % den.clone();
        (value.clone() - rem.clone()) / den.clone() * num.clone() + rem * num / den.clone()
    }
}

/// 値を軸方向へ広げながら減衰させる演算子。
///
/// 半径は、線形の減衰では半径の2乗、2次の減衰では半径の4乗が `V` と u64 に収まる範囲で指定する。
pub struct Falloff<P> {
    pub axis: FalloffAxis,
    pub z: ZoomLevel,
    pub radius: u32,
    pub direction: Option<Side>,
    pub pattern: FalloffPattern,
    _marker: PhantomData<fn() -> P>,
}

// `derive` では `P: Clone` を求めてしまうので、手で実装する
impl<P> Clone for Falloff<P> {
    fn clone(&self) -> Self {
        Self {
            axis: self.axis,
            z: self.z,
            radius: self.radius,
            direction: self.direction,
            pattern: self.pattern,
            _marker: PhantomData,
        }
    }
}

impl<P> Falloff<P> {
    pub fn new<T: Into<u8>>(
        axis: FalloffAxis,
        z: T,
        radius: u32,
        direction: Option<Side>,
        pattern: FalloffPattern,
    ) -> Result<Self, Error> {
        let z = ZoomLevel::new(z.into())?;
        Ok(Self {
            axis,
            z,
            radius,
            direction,
            pattern,
            _marker: PhantomData,
        })
    }
}

impl<P> Falloff<P> {
    /// 入力の各要素を近傍へ広げ、`wrap` した値の重なりを `resolve` で合成した木を返す。
    /// 塊ごとに作った木を入力の順に合成するので、`resolve` は結合的でなければならない。
    fn spread<V, A>(
        &self,
        input: QueryIter<'_, V>,
        attenuator: &Attenuator<V>,
        wrap: impl Fn(V) -> A + Send + Sync,
        resolve: impl Fn(&A, &A) -> A + Send + Sync,
    ) -> Result<SpatialIdMap<A>, Error>
    where
        V: SafeValue
            + Add<Output = V>
            + Sub<Output = V>
            + Mul<Output = V>
            + Div<Output = V>
            + Rem<Output = V>
            + TryFrom<u64>,
        A: SafeValue,
    {
        let spread_into = |mut tree: SpatialIdMap<A>,
                           moved: &mut Vec<FlexId>,
                           (id, value): &(FlexId, V)| {
            id.falloff_each(
                self.axis,
                self.z,
                self.radius,
                self.direction,
                attenuator,
                value,
                moved,
                |ids, value| tree.insert_with_flex_ids(ids.iter().copied(), wrap(value), &resolve),
            );
            tree
        };

        #[cfg(not(feature = "rayon"))]
        {
            let mut tree = SpatialIdMap::default();
            let mut moved = Vec::new();
            for item in input {
                tree = spread_into(tree, &mut moved, &item?);
            }
            Ok(tree)
        }

        #[cfg(feature = "rayon")]
        {
            use rayon::prelude::*;
            // 入力を区切って読むので、一度に持つ入力はこの数までに収まる
            const CHUNK: usize = 1 << 16;
            let merge = |mut a: SpatialIdMap<A>, b: SpatialIdMap<A>| {
                a.merge_with(&b, &resolve);
                a
            };
            let mut input = input.peekable();
            // 塊ごとに蓄積した木へ合成すると、木全体の複製が塊の数だけ走るので、最後に二分木状にまとめる
            let mut parts = Vec::new();
            while input.peek().is_some() {
                let chunk: Vec<(FlexId, V)> =
                    input.by_ref().take(CHUNK).collect::<Result<_, _>>()?;
                parts.push(
                    chunk
                        .par_iter()
                        .fold(
                            || (SpatialIdMap::default(), Vec::new()),
                            |(tree, mut moved), item| (spread_into(tree, &mut moved, item), moved),
                        )
                        .map(|(tree, _)| tree)
                        .reduce(SpatialIdMap::default, merge),
                );
            }
            Ok(parts.into_par_iter().reduce(SpatialIdMap::default, merge))
        }
    }
}

impl<P> Falloff<P> {
    fn raster_step(&self) -> raster::Step {
        raster::Step {
            axis: self.axis,
            z: self.z.get(),
            radius: self.radius,
            direction: self.direction,
            pattern: self.pattern,
        }
    }

    /// 入力の要素ごとに移した FlexId を木へ挿入して求める。どの集約規則・値の型でも使える。
    fn run_tree<'a, V>(&'a self, input: QueryIter<'a, V>) -> Result<QueryIter<'a, V>, Error>
    where
        V: SafeValue
            + 'static
            + Add<Output = V>
            + Sub<Output = V>
            + Mul<Output = V>
            + Div<Output = V>
            + Rem<Output = V>
            + TryFrom<u64>
            + Clone,
        P: MergePolicy<V>,
    {
        if self.radius == 0 {
            return Ok(input);
        }
        let attenuator = Attenuator::new(self.radius, self.pattern)?;

        if P::IS_COMMUTATIVE {
            let resolve = |a: &V, b: &V| P::resolve(a.clone(), b.clone());
            return Ok(self
                .spread(input, &attenuator, |value| value, resolve)?
                .into());
        }

        // 順序を問う規則や平均のように resolve_many を持つ規則は、2件ずつ畳み込むと値が変わるので、
        // 重なった値を入力の順に集めてから resolve_many で1回だけ合成する
        let gathered = self.spread(
            input,
            &attenuator,
            |value| vec![value],
            |a, b| [a.as_slice(), b].concat(),
        )?;
        // SpatialIdMap から出てくる列はカノニカル列なので、collect は木を下から一括で組める
        let resolved: SpatialIdMap<V> = gathered
            .iter()
            .filter_map(|(id, values)| Some((id, P::resolve_many(values.iter().cloned())?)))
            .collect();
        Ok(resolved.into())
    }
}

impl<V: SafeValue + 'static, P> UnaryOperator<V> for Falloff<P>
where
    V: Add<Output = V>
        + Sub<Output = V>
        + Mul<Output = V>
        + Div<Output = V>
        + Rem<Output = V>
        + TryFrom<u64>
        + Clone,
    P: MergePolicy<V>,
{
    fn run<'a>(&'a self, input: QueryIter<'a, V>) -> Result<QueryIter<'a, V>, Error> {
        if self.radius == 0 {
            return Ok(input);
        }
        // 半径が値の型に収まらないときは、どちらの経路でも同じエラーを返す
        Attenuator::<V>::new(self.radius, self.pattern)?;
        if !raster::supports::<V, P>() {
            return self.run_tree(input);
        }
        let items = input.collect::<Result<Vec<_>, _>>()?;
        match raster::try_run::<V, P>(&[self.raster_step()], items, raster::MAX_CELLS) {
            Ok((table, _)) => Ok(table.into()),
            Err(items) => self.run_tree(QueryIter::new(items.into_iter().map(Ok))),
        }
    }

    fn reverse_target(&self, bounds: RangeId, out: &mut Vec<RangeId>) {
        let r = self.radius as i64;
        // 順方向が Upper (+方向) へ広がるなら、出力へ届きうる入力は Lower (-方向) にある
        let d = match self.direction {
            Some(Side::Upper) => [-r, 0],
            Some(Side::Lower) => [0, r],
            None => [-r, r],
        };
        let (f, x, y) = match self.axis {
            FalloffAxis::F => (d, [0, 0], [0, 0]),
            FalloffAxis::X => ([0, 0], d, [0, 0]),
            FalloffAxis::Y => ([0, 0], [0, 0], d),
        };
        bounds.shift_range(self.z.get(), f, x, y, out);
    }

    fn validate(&self) -> Result<(), Error> {
        self.axis.check_radius(self.z, self.radius)?;
        Attenuator::<V>::new(self.radius, self.pattern).map(drop)
    }
}

/// 続けて書いた、集約規則が同じ falloff をまとめた演算子。
///
/// 段ごとに木へ戻さず、ラスターの経路でタイルのまま続けて求める。ラスターの経路で求められない段だけを木の経路で求め、
/// 次の段からまたラスターの経路を試す。結果と入力に要る範囲は、段を別々の演算子にしたときと同じになる。
pub(crate) struct FalloffChain<P> {
    pub(crate) steps: Vec<Falloff<P>>,
}

impl<V: SafeValue + 'static, P> UnaryOperator<V> for FalloffChain<P>
where
    V: Add<Output = V>
        + Sub<Output = V>
        + Mul<Output = V>
        + Div<Output = V>
        + Rem<Output = V>
        + TryFrom<u64>
        + Clone,
    P: MergePolicy<V>,
{
    fn run<'a>(&'a self, input: QueryIter<'a, V>) -> Result<QueryIter<'a, V>, Error> {
        // 半径 0 の段は入力をそのまま返すので、求める段から除く
        let steps: Vec<&'a Falloff<P>> = self.steps.iter().filter(|s| s.radius != 0).collect();
        let Some(first) = steps.first() else {
            return Ok(input);
        };
        // 段を別々の演算子にしたときと同じ順にエラーを返す。入力を読むのは最初の段だけ
        Attenuator::<V>::new(first.radius, first.pattern)?;
        if !raster::supports::<V, P>() {
            return steps
                .into_iter()
                .try_fold(input, |input, step| step.run_tree(input));
        }
        let mut items = input.collect::<Result<Vec<_>, _>>()?;
        for step in &steps[1..] {
            Attenuator::<V>::new(step.radius, step.pattern)?;
        }

        let raster_steps: Vec<raster::Step> = steps.iter().map(|s| s.raster_step()).collect();
        let mut done = 0;
        loop {
            let input =
                match raster::try_run::<V, P>(&raster_steps[done..], items, raster::MAX_CELLS) {
                    Ok((table, n)) => {
                        done += n;
                        if done == steps.len() {
                            return Ok(table.into());
                        }
                        table.into()
                    }
                    Err(back) => QueryIter::new(back.into_iter().map(Ok)),
                };
            // この段はラスターの経路で求められないので木の経路で求め、次の段からまたラスターの経路を試す
            let output = steps[done].run_tree(input)?;
            done += 1;
            if done == steps.len() {
                return Ok(output);
            }
            items = output.collect::<Result<Vec<_>, _>>()?;
        }
    }

    fn reverse_target(&self, output_target: RangeId, out: &mut Vec<RangeId>) {
        out.extend(UnaryOperator::<V>::input_bounds(self, vec![output_target]));
    }

    /// 後ろの段から順に、その段の入力に要る範囲へ戻す。段を別々の演算子にしたときと同じ範囲になる。
    fn input_bounds(&self, bounds: Vec<RangeId>) -> Vec<RangeId> {
        self.steps.iter().rev().fold(bounds, |bounds, step| {
            UnaryOperator::<V>::input_bounds(step, bounds)
        })
    }

    fn validate(&self) -> Result<(), Error> {
        self.steps.iter().try_for_each(UnaryOperator::<V>::validate)
    }
}
