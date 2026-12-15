"use strict";Object.defineProperty(exports, "__esModule", {value: true}); function _interopRequireWildcard(obj) { if (obj && obj.__esModule) { return obj; } else { var newObj = {}; if (obj != null) { for (var key in obj) { if (Object.prototype.hasOwnProperty.call(obj, key)) { newObj[key] = obj[key]; } } } newObj.default = obj; return newObj; } } function _optionalChain(ops) { let lastAccessLHS = undefined; let value = ops[0]; let i = 1; while (i < ops.length) { const op = ops[i]; const fn = ops[i + 1]; i += 2; if ((op === 'optionalAccess' || op === 'optionalCall') && value == null) { return undefined; } if (op === 'access' || op === 'optionalAccess') { lastAccessLHS = value; value = fn(value); } else if (op === 'call' || op === 'optionalCall') { value = fn((...args) => value.call(lastAccessLHS, ...args)); lastAccessLHS = undefined; } } return value; }// src/wasm/gen-parallel/worker_script.ts
var workerScript = "/* @ts-self-types=\"./spatial_id.d.ts\" */\nfunction startWorkers() {}\n\n\n/**\n * [`HttpSpatialIdMap`] \u306E `iter` \u3068 `timeInterval` \u304C\u8FD4\u3059\u3001\u8AAD\u3081\u305F\u5206\u305A\u3064\u8981\u7D20\u3092\u8FD4\u3059\u5217\u3002\n */\nclass HttpIter {\n    static __wrap(ptr) {\n        const obj = Object.create(HttpIter.prototype);\n        obj.__wbg_ptr = ptr;\n        HttpIterFinalization.register(obj, obj.__wbg_ptr, obj);\n        return obj;\n    }\n    __destroy_into_raw() {\n        const ptr = this.__wbg_ptr;\n        this.__wbg_ptr = 0;\n        HttpIterFinalization.unregister(this);\n        return ptr;\n    }\n    free() {\n        const ptr = this.__destroy_into_raw();\n        wasm.__wbg_httpiter_free(ptr, 0);\n    }\n    /**\n     * \u6B21\u306E\u307E\u3068\u307E\u308A\u3092 `[ID \u306E\u6570\u5024\u5217, \u5024\u306E\u914D\u5217]` \u3067\u8FD4\u3059\u3002\u7D42\u308F\u3063\u305F\u3089 `undefined` \u3092\u8FD4\u3059\u3002\n     * @returns {Promise<[Float64Array, unknown[]] | undefined>}\n     */\n    next() {\n        const ret = wasm.httpiter_next(this.__wbg_ptr);\n        return ret;\n    }\n}\nif (Symbol.dispose) HttpIter.prototype[Symbol.dispose] = HttpIter.prototype.free;\n\n/**\n * \u5024\u306F\u958B\u304F\u3068\u304D\u306B\u6307\u5B9A\u3057\u305F\u578B\u3067\u8AAD\u307F\u3001JS \u306E\u30D7\u30EA\u30DF\u30C6\u30A3\u30D6\u3067\u8FD4\u3059\u3002\n */\nclass HttpSpatialIdMap {\n    static __wrap(ptr) {\n        const obj = Object.create(HttpSpatialIdMap.prototype);\n        obj.__wbg_ptr = ptr;\n        HttpSpatialIdMapFinalization.register(obj, obj.__wbg_ptr, obj);\n        return obj;\n    }\n    __destroy_into_raw() {\n        const ptr = this.__wbg_ptr;\n        this.__wbg_ptr = 0;\n        HttpSpatialIdMapFinalization.unregister(this);\n        return ptr;\n    }\n    free() {\n        const ptr = this.__destroy_into_raw();\n        wasm.__wbg_httpspatialidmap_free(ptr, 0);\n    }\n    /**\n     * @returns {Promise<number>}\n     */\n    count() {\n        const ret = wasm.httpspatialidmap_count(this.__wbg_ptr);\n        return ret;\n    }\n    /**\n     * @param {Float64Array | number[]} id\n     * @returns {Promise<[Float64Array, unknown[]]>}\n     */\n    getOverlapping(id) {\n        const ptr0 = passArrayF64ToWasm0(id, wasm.__wbindgen_malloc);\n        const len0 = WASM_VECTOR_LEN;\n        const ret = wasm.httpspatialidmap_getOverlapping(this.__wbg_ptr, ptr0, len0);\n        if (ret[2]) {\n            throw takeFromExternrefTable0(ret[1]);\n        }\n        return takeFromExternrefTable0(ret[0]);\n    }\n    /**\n     * @param {Float64Array | number[]} id\n     * @returns {Promise<[Float64Array, unknown[]]>}\n     */\n    get(id) {\n        const ptr0 = passArrayF64ToWasm0(id, wasm.__wbindgen_malloc);\n        const len0 = WASM_VECTOR_LEN;\n        const ret = wasm.httpspatialidmap_get(this.__wbg_ptr, ptr0, len0);\n        if (ret[2]) {\n            throw takeFromExternrefTable0(ret[1]);\n        }\n        return takeFromExternrefTable0(ret[0]);\n    }\n    /**\n     * @returns {boolean}\n     */\n    isEmpty() {\n        const ret = wasm.httpspatialidmap_isEmpty(this.__wbg_ptr);\n        return ret !== 0;\n    }\n    /**\n     * @returns {HttpIter}\n     */\n    iter() {\n        const ret = wasm.httpspatialidmap_iter(this.__wbg_ptr);\n        return HttpIter.__wrap(ret);\n    }\n    /**\n     * \u5217\u6319\u578B\u306E\u30D5\u30A1\u30A4\u30EB\u3092\u958B\u304D\u3001\u5024\u3092\u30D0\u30EA\u30A2\u30F3\u30C8\u306E\u540D\u524D\u306E\u6587\u5B57\u5217\u3067\u8FD4\u3059\u3002\n     * @param {string} url\n     * @param {string[]} variants\n     * @returns {Promise<HttpSpatialIdMap>}\n     */\n    static openEnum(url, variants) {\n        let ptr0, len0, ptr1, len1;\n        try {\n            ptr0 = passStringToWasm0(url, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);\n            len0 = WASM_VECTOR_LEN;\n            ptr1 = passArrayJsValueToWasm0(variants, wasm.__wbindgen_malloc);\n            len1 = WASM_VECTOR_LEN;\n        } catch (e) {\n            if (ptr1) { wasm.__externref_drop_slice(ptr1, len1); wasm.__wbindgen_free(ptr1, len1 * 4, 4); }\n            if (ptr0) { wasm.__wbindgen_free(ptr0, len0 * 1, 1); }\n            throw e;\n        }\n        const ret = wasm.httpspatialidmap_openEnum(ptr0, len0, ptr1, len1);\n        return ret;\n    }\n    /**\n     * `valueType` \u306F\u30D5\u30A1\u30A4\u30EB\u306B\u8A18\u9332\u3057\u305F\u5024\u306E\u578B\u540D\uFF08`empty`\u3001`uint8`\u301C`uint64`\u3001`int8`\u301C`int64`\u3001`boolean`\u3001`string`\uFF09\u3002\n     * @param {string} url\n     * @param {string} value_type\n     * @returns {Promise<HttpSpatialIdMap>}\n     */\n    static open(url, value_type) {\n        let ptr0, len0, ptr1, len1;\n        try {\n            ptr0 = passStringToWasm0(url, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);\n            len0 = WASM_VECTOR_LEN;\n            ptr1 = passStringToWasm0(value_type, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);\n            len1 = WASM_VECTOR_LEN;\n        } catch (e) {\n            if (ptr1) { wasm.__wbindgen_free(ptr1, len1 * 1, 1); }\n            if (ptr0) { wasm.__wbindgen_free(ptr0, len0 * 1, 1); }\n            throw e;\n        }\n        const ret = wasm.httpspatialidmap_open(ptr0, len0, ptr1, len1);\n        return ret;\n    }\n    /**\n     * @param {Float64Array | number[]} allowed_intervals\n     * @returns {HttpIter}\n     */\n    timeInterval(allowed_intervals) {\n        const ptr0 = passArrayF64ToWasm0(allowed_intervals, wasm.__wbindgen_malloc);\n        const len0 = WASM_VECTOR_LEN;\n        const ret = wasm.httpspatialidmap_timeInterval(this.__wbg_ptr, ptr0, len0);\n        if (ret[2]) {\n            throw takeFromExternrefTable0(ret[1]);\n        }\n        return HttpIter.__wrap(ret[0]);\n    }\n    /**\n     * \u30D5\u30A1\u30A4\u30EB\u306B\u8A18\u9332\u3055\u308C\u3066\u3044\u308B\u5024\u306E\u578B\u3060\u3051\u3092\u8AAD\u3080\u3002\u5217\u6319\u578B\u306F\u30D0\u30EA\u30A2\u30F3\u30C8\u306E\u540D\u524D\u306E\u914D\u5217\u3001\u305D\u308C\u4EE5\u5916\u306F\u578B\u540D\u306E\u6587\u5B57\u5217\u3092\u8FD4\u3059\u3002\n     * @param {string} url\n     * @returns {Promise<any>}\n     */\n    static valueType(url) {\n        const ptr0 = passStringToWasm0(url, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);\n        const len0 = WASM_VECTOR_LEN;\n        const ret = wasm.httpspatialidmap_valueType(ptr0, len0);\n        return ret;\n    }\n}\nif (Symbol.dispose) HttpSpatialIdMap.prototype[Symbol.dispose] = HttpSpatialIdMap.prototype.free;\n\nclass Query {\n    __destroy_into_raw() {\n        const ptr = this.__wbg_ptr;\n        this.__wbg_ptr = 0;\n        QueryFinalization.unregister(this);\n        return ptr;\n    }\n    free() {\n        const ptr = this.__destroy_into_raw();\n        wasm.__wbg_query_free(ptr, 0);\n    }\n    /**\n     * @param {string} name\n     * @param {HttpSpatialIdMap} map\n     */\n    bindHttpMap(name, map) {\n        _assertClass(map, HttpSpatialIdMap);\n        const ptr0 = passStringToWasm0(name, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);\n        const len0 = WASM_VECTOR_LEN;\n        wasm.query_bindHttpMap(this.__wbg_ptr, ptr0, len0, map.__wbg_ptr);\n    }\n    /**\n     * @param {string} name\n     * @param {SpatialIdMap} map\n     */\n    bindMap(name, map) {\n        _assertClass(map, SpatialIdMap);\n        const ptr0 = passStringToWasm0(name, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);\n        const len0 = WASM_VECTOR_LEN;\n        wasm.query_bindMap(this.__wbg_ptr, ptr0, len0, map.__wbg_ptr);\n    }\n    /**\n     * [`get`](Self::get) \u3068\u540C\u3058\u3060\u304C\u3001\u3069\u3061\u3089\u306E\u8AAD\u307F\u65B9\u306E Query \u3082\u8A55\u4FA1\u3067\u304D\u308B\u3002\n     *\n     * \u975E\u540C\u671F\u306E\u8A55\u4FA1\u306F RangeId \u3067\u8FD4\u3059\u306E\u3067\u3001\u540C\u3058\u9818\u57DF\u3092\u8868\u3059 FlexId \u306B\u76F4\u3057\u3066\u8FD4\u3059\u3002\n     * `signal` \u304C\u4E2D\u65AD\u3055\u308C\u308B\u3068\u3001`signal.reason` \u3067 reject \u3059\u308B\u3002\n     * @param {Float64Array | number[] | null | undefined} targets\n     * @param {boolean} overlapping\n     * @param {AbortSignal | null} [signal]\n     * @returns {[Float64Array, unknown[]]}\n     */\n    getAsync(targets, overlapping, signal) {\n        const val2 = +overlapping;\n        let ptr, ptr0, len0;\n        try {\n            ptr = this.__destroy_into_raw();\n            ptr0 = isLikeNone(targets) ? 0 : passArrayF64ToWasm0(targets, wasm.__wbindgen_malloc);\n            len0 = WASM_VECTOR_LEN;\n        } catch (e) {\n            if (ptr0) { wasm.__wbindgen_free(ptr0, len0 * 8, 8); }\n            if (ptr) wasm.__wbg_query_free(ptr, 1);\n            throw e;\n        }\n        const ret = wasm.query_getAsync(ptr, ptr0, len0, val2, isLikeNone(signal) ? 0 : addToExternrefTable0(signal));\n        return ret;\n    }\n    /**\n     * `targets` \u306E\u4E2D\u306B\u3042\u308B\u90E8\u5206\u3092 `[FlexId \u306E\u6570\u5024\u5217, \u5024\u306E\u914D\u5217]` \u3067\u8FD4\u3059\u3002`targets` \u3092\u7701\u304F\u3068\u5168\u4F53\u3092\u8FD4\u3059\u3002\n     *\n     * `overlapping` \u306E\u3068\u304D `targets` \u3067\u5207\u308A\u53D6\u3089\u306A\u3044\u3002\n     * @param {Float64Array | number[] | null | undefined} targets\n     * @param {boolean} overlapping\n     * @returns {[Float64Array, unknown[]]}\n     */\n    get(targets, overlapping) {\n        const val2 = +overlapping;\n        let ptr, ptr0, len0;\n        try {\n            ptr = this.__destroy_into_raw();\n            ptr0 = isLikeNone(targets) ? 0 : passArrayF64ToWasm0(targets, wasm.__wbindgen_malloc);\n            len0 = WASM_VECTOR_LEN;\n        } catch (e) {\n            if (ptr0) { wasm.__wbindgen_free(ptr0, len0 * 8, 8); }\n            if (ptr) wasm.__wbg_query_free(ptr, 1);\n            throw e;\n        }\n        const ret = wasm.query_get(ptr, ptr0, len0, val2);\n        if (ret[2]) {\n            throw takeFromExternrefTable0(ret[1]);\n        }\n        return takeFromExternrefTable0(ret[0]);\n    }\n    /**\n     * @param {string} plan_json\n     */\n    constructor(plan_json) {\n        const ptr0 = passStringToWasm0(plan_json, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);\n        const len0 = WASM_VECTOR_LEN;\n        const ret = wasm.query_new(ptr0, len0);\n        if (ret[2]) {\n            throw takeFromExternrefTable0(ret[1]);\n        }\n        this.__wbg_ptr = ret[0];\n        QueryFinalization.register(this, this.__wbg_ptr, this);\n        return this;\n    }\n    /**\n     * @param {AbortSignal | null} [signal]\n     * @returns {Promise<SpatialIdMap>}\n     */\n    toMapAsync(signal) {\n        const ptr = this.__destroy_into_raw();\n        const ret = wasm.query_toMapAsync(ptr, isLikeNone(signal) ? 0 : addToExternrefTable0(signal));\n        return ret;\n    }\n    /**\n     * @returns {SpatialIdMap}\n     */\n    toMap() {\n        const ptr = this.__destroy_into_raw();\n        const ret = wasm.query_toMap(ptr);\n        if (ret[2]) {\n            throw takeFromExternrefTable0(ret[1]);\n        }\n        return SpatialIdMap.__wrap(ret[0]);\n    }\n    /**\n     * @param {AbortSignal | null} [signal]\n     * @returns {Promise<SpatialIdSet>}\n     */\n    toSetAsync(signal) {\n        const ptr = this.__destroy_into_raw();\n        const ret = wasm.query_toSetAsync(ptr, isLikeNone(signal) ? 0 : addToExternrefTable0(signal));\n        return ret;\n    }\n    /**\n     * @returns {SpatialIdSet}\n     */\n    toSet() {\n        const ptr = this.__destroy_into_raw();\n        const ret = wasm.query_toSet(ptr);\n        if (ret[2]) {\n            throw takeFromExternrefTable0(ret[1]);\n        }\n        return SpatialIdSet.__wrap(ret[0]);\n    }\n    validate() {\n        const ptr = this.__destroy_into_raw();\n        const ret = wasm.query_validate(ptr);\n        if (ret[1]) {\n            throw takeFromExternrefTable0(ret[0]);\n        }\n    }\n}\nif (Symbol.dispose) Query.prototype[Symbol.dispose] = Query.prototype.free;\n\n/**\n * \u5024\u306F [`Value`] \u3067\u6301\u3064\u3002\n */\nclass SpatialIdMap {\n    static __wrap(ptr) {\n        const obj = Object.create(SpatialIdMap.prototype);\n        obj.__wbg_ptr = ptr;\n        SpatialIdMapFinalization.register(obj, obj.__wbg_ptr, obj);\n        return obj;\n    }\n    __destroy_into_raw() {\n        const ptr = this.__wbg_ptr;\n        this.__wbg_ptr = 0;\n        SpatialIdMapFinalization.unregister(this);\n        return ptr;\n    }\n    free() {\n        const ptr = this.__destroy_into_raw();\n        wasm.__wbg_spatialidmap_free(ptr, 0);\n    }\n    clear() {\n        wasm.spatialidmap_clear(this.__wbg_ptr);\n    }\n    /**\n     * @returns {number}\n     */\n    count() {\n        const ret = wasm.spatialidmap_count(this.__wbg_ptr);\n        return ret >>> 0;\n    }\n    /**\n     * @returns {[Float64Array, unknown[]]}\n     */\n    entries() {\n        const ret = wasm.spatialidmap_entries(this.__wbg_ptr);\n        return ret;\n    }\n    /**\n     * @param {SpatialIdSet} set\n     * @returns {SpatialIdMap}\n     */\n    static fromSet(set) {\n        _assertClass(set, SpatialIdSet);\n        const ret = wasm.spatialidmap_fromSet(set.__wbg_ptr);\n        return SpatialIdMap.__wrap(ret);\n    }\n    /**\n     * @param {Float64Array | number[]} id\n     * @returns {[Float64Array, unknown[]]}\n     */\n    getOverlapping(id) {\n        const ptr0 = passArrayF64ToWasm0(id, wasm.__wbindgen_malloc);\n        const len0 = WASM_VECTOR_LEN;\n        const ret = wasm.spatialidmap_getOverlapping(this.__wbg_ptr, ptr0, len0);\n        if (ret[2]) {\n            throw takeFromExternrefTable0(ret[1]);\n        }\n        return takeFromExternrefTable0(ret[0]);\n    }\n    /**\n     * \u53D6\u5F97\u7CFB\u306F `[FlexId \u306E\u6570\u5024\u5217, \u5024\u306E\u914D\u5217]` \u3092\u8FD4\u3059\u3002`RangeId` \u3068 `SingleId` \u3078\u306E\u5909\u63DB\u306F TS \u5074\u3067\u884C\u3046\u3002\n     * @param {Float64Array | number[]} id\n     * @returns {[Float64Array, unknown[]]}\n     */\n    get(id) {\n        const ptr0 = passArrayF64ToWasm0(id, wasm.__wbindgen_malloc);\n        const len0 = WASM_VECTOR_LEN;\n        const ret = wasm.spatialidmap_get(this.__wbg_ptr, ptr0, len0);\n        if (ret[2]) {\n            throw takeFromExternrefTable0(ret[1]);\n        }\n        return takeFromExternrefTable0(ret[0]);\n    }\n    /**\n     * @param {Float64Array | number[]} id\n     * @param {unknown} value\n     */\n    insert(id, value) {\n        const ptr0 = passArrayF64ToWasm0(id, wasm.__wbindgen_malloc);\n        const len0 = WASM_VECTOR_LEN;\n        const ret = wasm.spatialidmap_insert(this.__wbg_ptr, ptr0, len0, value);\n        if (ret[1]) {\n            throw takeFromExternrefTable0(ret[0]);\n        }\n    }\n    /**\n     * @returns {boolean}\n     */\n    isEmpty() {\n        const ret = wasm.spatialidmap_isEmpty(this.__wbg_ptr);\n        return ret !== 0;\n    }\n    constructor() {\n        const ret = wasm.spatialidmap_new();\n        this.__wbg_ptr = ret;\n        SpatialIdMapFinalization.register(this, this.__wbg_ptr, this);\n        return this;\n    }\n    /**\n     * @param {Float64Array | number[]} id\n     * @returns {[Float64Array, unknown[]]}\n     */\n    removeOverlapping(id) {\n        const ptr0 = passArrayF64ToWasm0(id, wasm.__wbindgen_malloc);\n        const len0 = WASM_VECTOR_LEN;\n        const ret = wasm.spatialidmap_removeOverlapping(this.__wbg_ptr, ptr0, len0);\n        if (ret[2]) {\n            throw takeFromExternrefTable0(ret[1]);\n        }\n        return takeFromExternrefTable0(ret[0]);\n    }\n    /**\n     * @param {Float64Array | number[]} id\n     * @returns {[Float64Array, unknown[]]}\n     */\n    remove(id) {\n        const ptr0 = passArrayF64ToWasm0(id, wasm.__wbindgen_malloc);\n        const len0 = WASM_VECTOR_LEN;\n        const ret = wasm.spatialidmap_remove(this.__wbg_ptr, ptr0, len0);\n        if (ret[2]) {\n            throw takeFromExternrefTable0(ret[1]);\n        }\n        return takeFromExternrefTable0(ret[0]);\n    }\n    /**\n     * @param {Float64Array | number[]} id\n     * @returns {[Float64Array, unknown[]]}\n     */\n    spatialFaceNeighbors(id) {\n        const ptr0 = passArrayF64ToWasm0(id, wasm.__wbindgen_malloc);\n        const len0 = WASM_VECTOR_LEN;\n        const ret = wasm.spatialidmap_spatialFaceNeighbors(this.__wbg_ptr, ptr0, len0);\n        if (ret[2]) {\n            throw takeFromExternrefTable0(ret[1]);\n        }\n        return takeFromExternrefTable0(ret[0]);\n    }\n    /**\n     * @param {Float64Array | number[]} allowed_intervals\n     * @returns {[Float64Array, unknown[]]}\n     */\n    timeInterval(allowed_intervals) {\n        const ptr0 = passArrayF64ToWasm0(allowed_intervals, wasm.__wbindgen_malloc);\n        const len0 = WASM_VECTOR_LEN;\n        const ret = wasm.spatialidmap_timeInterval(this.__wbg_ptr, ptr0, len0);\n        if (ret[2]) {\n            throw takeFromExternrefTable0(ret[1]);\n        }\n        return takeFromExternrefTable0(ret[0]);\n    }\n}\nif (Symbol.dispose) SpatialIdMap.prototype[Symbol.dispose] = SpatialIdMap.prototype.free;\n\nclass SpatialIdSet {\n    static __wrap(ptr) {\n        const obj = Object.create(SpatialIdSet.prototype);\n        obj.__wbg_ptr = ptr;\n        SpatialIdSetFinalization.register(obj, obj.__wbg_ptr, obj);\n        return obj;\n    }\n    __destroy_into_raw() {\n        const ptr = this.__wbg_ptr;\n        this.__wbg_ptr = 0;\n        SpatialIdSetFinalization.unregister(this);\n        return ptr;\n    }\n    free() {\n        const ptr = this.__destroy_into_raw();\n        wasm.__wbg_spatialidset_free(ptr, 0);\n    }\n    clear() {\n        wasm.spatialidset_clear(this.__wbg_ptr);\n    }\n    /**\n     * @returns {number}\n     */\n    count() {\n        const ret = wasm.spatialidset_count(this.__wbg_ptr);\n        return ret >>> 0;\n    }\n    /**\n     * @param {SpatialIdSet} other\n     * @returns {SpatialIdSet}\n     */\n    difference(other) {\n        _assertClass(other, SpatialIdSet);\n        const ret = wasm.spatialidset_difference(this.__wbg_ptr, other.__wbg_ptr);\n        return SpatialIdSet.__wrap(ret);\n    }\n    /**\n     * @param {SpatialIdMap} map\n     * @returns {SpatialIdSet}\n     */\n    static fromMap(map) {\n        _assertClass(map, SpatialIdMap);\n        const ret = wasm.spatialidset_fromMap(map.__wbg_ptr);\n        return SpatialIdSet.__wrap(ret);\n    }\n    /**\n     * @param {Float64Array | number[]} id\n     * @returns {Float64Array}\n     */\n    getOverlapping(id) {\n        const ptr0 = passArrayF64ToWasm0(id, wasm.__wbindgen_malloc);\n        const len0 = WASM_VECTOR_LEN;\n        const ret = wasm.spatialidset_getOverlapping(this.__wbg_ptr, ptr0, len0);\n        if (ret[3]) {\n            throw takeFromExternrefTable0(ret[2]);\n        }\n        var v2 = getArrayF64FromWasm0(ret[0], ret[1]).slice();\n        wasm.__wbindgen_free(ret[0], ret[1] * 8, 8);\n        return v2;\n    }\n    /**\n     * \u53D6\u5F97\u7CFB\u306F FlexId \u306E\u6570\u5024\u5217\u3092\u8FD4\u3059\u3002`RangeId` \u3068 `SingleId` \u3078\u306E\u5909\u63DB\u306F TS \u5074\u3067\u884C\u3046\u3002\n     * @param {Float64Array | number[]} id\n     * @returns {Float64Array}\n     */\n    get(id) {\n        const ptr0 = passArrayF64ToWasm0(id, wasm.__wbindgen_malloc);\n        const len0 = WASM_VECTOR_LEN;\n        const ret = wasm.spatialidset_get(this.__wbg_ptr, ptr0, len0);\n        if (ret[3]) {\n            throw takeFromExternrefTable0(ret[2]);\n        }\n        var v2 = getArrayF64FromWasm0(ret[0], ret[1]).slice();\n        wasm.__wbindgen_free(ret[0], ret[1] * 8, 8);\n        return v2;\n    }\n    /**\n     * @returns {Float64Array}\n     */\n    ids() {\n        const ret = wasm.spatialidset_ids(this.__wbg_ptr);\n        var v1 = getArrayF64FromWasm0(ret[0], ret[1]).slice();\n        wasm.__wbindgen_free(ret[0], ret[1] * 8, 8);\n        return v1;\n    }\n    /**\n     * @param {Float64Array | number[]} id\n     */\n    insert(id) {\n        const ptr0 = passArrayF64ToWasm0(id, wasm.__wbindgen_malloc);\n        const len0 = WASM_VECTOR_LEN;\n        const ret = wasm.spatialidset_insert(this.__wbg_ptr, ptr0, len0);\n        if (ret[1]) {\n            throw takeFromExternrefTable0(ret[0]);\n        }\n    }\n    /**\n     * @param {SpatialIdSet} other\n     * @returns {SpatialIdSet}\n     */\n    intersection(other) {\n        _assertClass(other, SpatialIdSet);\n        const ret = wasm.spatialidset_intersection(this.__wbg_ptr, other.__wbg_ptr);\n        return SpatialIdSet.__wrap(ret);\n    }\n    /**\n     * @returns {boolean}\n     */\n    isEmpty() {\n        const ret = wasm.spatialidset_isEmpty(this.__wbg_ptr);\n        return ret !== 0;\n    }\n    constructor() {\n        const ret = wasm.spatialidset_new();\n        this.__wbg_ptr = ret;\n        SpatialIdSetFinalization.register(this, this.__wbg_ptr, this);\n        return this;\n    }\n    /**\n     * @param {Float64Array | number[]} id\n     * @returns {Float64Array}\n     */\n    removeOverlapping(id) {\n        const ptr0 = passArrayF64ToWasm0(id, wasm.__wbindgen_malloc);\n        const len0 = WASM_VECTOR_LEN;\n        const ret = wasm.spatialidset_removeOverlapping(this.__wbg_ptr, ptr0, len0);\n        if (ret[3]) {\n            throw takeFromExternrefTable0(ret[2]);\n        }\n        var v2 = getArrayF64FromWasm0(ret[0], ret[1]).slice();\n        wasm.__wbindgen_free(ret[0], ret[1] * 8, 8);\n        return v2;\n    }\n    /**\n     * @param {Float64Array | number[]} id\n     * @returns {Float64Array}\n     */\n    remove(id) {\n        const ptr0 = passArrayF64ToWasm0(id, wasm.__wbindgen_malloc);\n        const len0 = WASM_VECTOR_LEN;\n        const ret = wasm.spatialidset_remove(this.__wbg_ptr, ptr0, len0);\n        if (ret[3]) {\n            throw takeFromExternrefTable0(ret[2]);\n        }\n        var v2 = getArrayF64FromWasm0(ret[0], ret[1]).slice();\n        wasm.__wbindgen_free(ret[0], ret[1] * 8, 8);\n        return v2;\n    }\n    /**\n     * @param {Float64Array | number[]} id\n     * @returns {Float64Array}\n     */\n    spatialFaceNeighbors(id) {\n        const ptr0 = passArrayF64ToWasm0(id, wasm.__wbindgen_malloc);\n        const len0 = WASM_VECTOR_LEN;\n        const ret = wasm.spatialidset_spatialFaceNeighbors(this.__wbg_ptr, ptr0, len0);\n        if (ret[3]) {\n            throw takeFromExternrefTable0(ret[2]);\n        }\n        var v2 = getArrayF64FromWasm0(ret[0], ret[1]).slice();\n        wasm.__wbindgen_free(ret[0], ret[1] * 8, 8);\n        return v2;\n    }\n    /**\n     * @param {Float64Array | number[]} allowed_intervals\n     * @returns {Float64Array}\n     */\n    timeInterval(allowed_intervals) {\n        const ptr0 = passArrayF64ToWasm0(allowed_intervals, wasm.__wbindgen_malloc);\n        const len0 = WASM_VECTOR_LEN;\n        const ret = wasm.spatialidset_timeInterval(this.__wbg_ptr, ptr0, len0);\n        if (ret[3]) {\n            throw takeFromExternrefTable0(ret[2]);\n        }\n        var v2 = getArrayF64FromWasm0(ret[0], ret[1]).slice();\n        wasm.__wbindgen_free(ret[0], ret[1] * 8, 8);\n        return v2;\n    }\n    /**\n     * @param {SpatialIdSet} other\n     * @returns {SpatialIdSet}\n     */\n    union(other) {\n        _assertClass(other, SpatialIdSet);\n        const ret = wasm.spatialidset_union(this.__wbg_ptr, other.__wbg_ptr);\n        return SpatialIdSet.__wrap(ret);\n    }\n}\nif (Symbol.dispose) SpatialIdSet.prototype[Symbol.dispose] = SpatialIdSet.prototype.free;\n\n/**\n * @param {Float64Array | number[]} coords\n * @param {number} radius_m\n * @param {number} z\n * @returns {Float64Array}\n */\nfunction geometryCylinderCoverRangeIds(coords, radius_m, z) {\n    const val2 = +radius_m;\n    const val3 = +z;\n    const ptr0 = passArrayF64ToWasm0(coords, wasm.__wbindgen_malloc);\n    const len0 = WASM_VECTOR_LEN;\n    const ret = wasm.geometryCylinderCoverRangeIds(ptr0, len0, val2, val3);\n    if (ret[3]) {\n        throw takeFromExternrefTable0(ret[2]);\n    }\n    var v4 = getArrayF64FromWasm0(ret[0], ret[1]).slice();\n    wasm.__wbindgen_free(ret[0], ret[1] * 8, 8);\n    return v4;\n}\n\n/**\n * @param {Float64Array | number[]} coords\n * @param {number} radius_m\n * @param {number} z\n * @returns {Float64Array}\n */\nfunction geometryCylinderCoverSingleIds(coords, radius_m, z) {\n    const val2 = +radius_m;\n    const val3 = +z;\n    const ptr0 = passArrayF64ToWasm0(coords, wasm.__wbindgen_malloc);\n    const len0 = WASM_VECTOR_LEN;\n    const ret = wasm.geometryCylinderCoverSingleIds(ptr0, len0, val2, val3);\n    if (ret[3]) {\n        throw takeFromExternrefTable0(ret[2]);\n    }\n    var v4 = getArrayF64FromWasm0(ret[0], ret[1]).slice();\n    wasm.__wbindgen_free(ret[0], ret[1] * 8, 8);\n    return v4;\n}\n\n/**\n * @param {Float64Array | number[]} coords\n * @param {number} radius_m\n * @param {number} z\n * @returns {Array<any>}\n */\nfunction geometryCylinderRoughSurfacesWithZ(coords, radius_m, z) {\n    const val2 = +radius_m;\n    const val3 = +z;\n    const ptr0 = passArrayF64ToWasm0(coords, wasm.__wbindgen_malloc);\n    const len0 = WASM_VECTOR_LEN;\n    const ret = wasm.geometryCylinderRoughSurfacesWithZ(ptr0, len0, val2, val3);\n    if (ret[2]) {\n        throw takeFromExternrefTable0(ret[1]);\n    }\n    return takeFromExternrefTable0(ret[0]);\n}\n\n/**\n * @param {Float64Array | number[]} coords\n * @param {number} z\n * @returns {Float64Array}\n */\nfunction geometryLineCoverSingleIds(coords, z) {\n    const val2 = +z;\n    const ptr0 = passArrayF64ToWasm0(coords, wasm.__wbindgen_malloc);\n    const len0 = WASM_VECTOR_LEN;\n    const ret = wasm.geometryLineCoverSingleIds(ptr0, len0, val2);\n    if (ret[3]) {\n        throw takeFromExternrefTable0(ret[2]);\n    }\n    var v3 = getArrayF64FromWasm0(ret[0], ret[1]).slice();\n    wasm.__wbindgen_free(ret[0], ret[1] * 8, 8);\n    return v3;\n}\n\n/**\n * @param {Float64Array | number[]} coords\n * @param {number} z\n * @returns {Float64Array}\n */\nfunction geometryPolygonCoverSingleIds(coords, z) {\n    const val2 = +z;\n    const ptr0 = passArrayF64ToWasm0(coords, wasm.__wbindgen_malloc);\n    const len0 = WASM_VECTOR_LEN;\n    const ret = wasm.geometryPolygonCoverSingleIds(ptr0, len0, val2);\n    if (ret[3]) {\n        throw takeFromExternrefTable0(ret[2]);\n    }\n    var v3 = getArrayF64FromWasm0(ret[0], ret[1]).slice();\n    wasm.__wbindgen_free(ret[0], ret[1] * 8, 8);\n    return v3;\n}\n\n/**\n * @param {Float64Array | number[]} coords\n * @param {number} epsilon_m\n * @returns {Float64Array}\n */\nfunction geometryPolygonCreate(coords, epsilon_m) {\n    const val2 = +epsilon_m;\n    const ptr0 = passArrayF64ToWasm0(coords, wasm.__wbindgen_malloc);\n    const len0 = WASM_VECTOR_LEN;\n    const ret = wasm.geometryPolygonCreate(ptr0, len0, val2);\n    if (ret[3]) {\n        throw takeFromExternrefTable0(ret[2]);\n    }\n    var v3 = getArrayF64FromWasm0(ret[0], ret[1]).slice();\n    wasm.__wbindgen_free(ret[0], ret[1] * 8, 8);\n    return v3;\n}\n\n/**\n * @param {Float64Array | number[]} coords\n * @returns {Float64Array}\n */\nfunction geometryPolygonExpandTriangles(coords) {\n    const ptr0 = passArrayF64ToWasm0(coords, wasm.__wbindgen_malloc);\n    const len0 = WASM_VECTOR_LEN;\n    const ret = wasm.geometryPolygonExpandTriangles(ptr0, len0);\n    if (ret[3]) {\n        throw takeFromExternrefTable0(ret[2]);\n    }\n    var v2 = getArrayF64FromWasm0(ret[0], ret[1]).slice();\n    wasm.__wbindgen_free(ret[0], ret[1] * 8, 8);\n    return v2;\n}\n\n/**\n * @param {Float64Array | number[]} coords\n * @param {Uint32Array | number[]} ring_lens\n * @param {number} epsilon_m\n * @param {number} z\n * @returns {Float64Array}\n */\nfunction geometrySolidCoverRangeIds(coords, ring_lens, epsilon_m, z) {\n    const val3 = +epsilon_m;\n    const val4 = +z;\n    let ptr0, len0, ptr1, len1;\n    try {\n        ptr0 = passArrayF64ToWasm0(coords, wasm.__wbindgen_malloc);\n        len0 = WASM_VECTOR_LEN;\n        ptr1 = passArray32ToWasm0(ring_lens, wasm.__wbindgen_malloc);\n        len1 = WASM_VECTOR_LEN;\n    } catch (e) {\n        if (ptr1) { wasm.__wbindgen_free(ptr1, len1 * 4, 4); }\n        if (ptr0) { wasm.__wbindgen_free(ptr0, len0 * 8, 8); }\n        throw e;\n    }\n    const ret = wasm.geometrySolidCoverRangeIds(ptr0, len0, ptr1, len1, val3, val4);\n    if (ret[3]) {\n        throw takeFromExternrefTable0(ret[2]);\n    }\n    var v5 = getArrayF64FromWasm0(ret[0], ret[1]).slice();\n    wasm.__wbindgen_free(ret[0], ret[1] * 8, 8);\n    return v5;\n}\n\n/**\n * @param {Float64Array | number[]} coords\n * @param {Uint32Array | number[]} ring_lens\n * @param {number} epsilon_m\n * @param {number} z\n * @returns {Float64Array}\n */\nfunction geometrySolidCoverSingleIds(coords, ring_lens, epsilon_m, z) {\n    const val3 = +epsilon_m;\n    const val4 = +z;\n    let ptr0, len0, ptr1, len1;\n    try {\n        ptr0 = passArrayF64ToWasm0(coords, wasm.__wbindgen_malloc);\n        len0 = WASM_VECTOR_LEN;\n        ptr1 = passArray32ToWasm0(ring_lens, wasm.__wbindgen_malloc);\n        len1 = WASM_VECTOR_LEN;\n    } catch (e) {\n        if (ptr1) { wasm.__wbindgen_free(ptr1, len1 * 4, 4); }\n        if (ptr0) { wasm.__wbindgen_free(ptr0, len0 * 8, 8); }\n        throw e;\n    }\n    const ret = wasm.geometrySolidCoverSingleIds(ptr0, len0, ptr1, len1, val3, val4);\n    if (ret[3]) {\n        throw takeFromExternrefTable0(ret[2]);\n    }\n    var v5 = getArrayF64FromWasm0(ret[0], ret[1]).slice();\n    wasm.__wbindgen_free(ret[0], ret[1] * 8, 8);\n    return v5;\n}\n\n/**\n * @param {Float64Array | number[]} coords\n * @param {Uint32Array | number[]} ring_lens\n * @param {number} epsilon_m\n */\nfunction geometrySolidValidate(coords, ring_lens, epsilon_m) {\n    const val3 = +epsilon_m;\n    let ptr0, len0, ptr1, len1;\n    try {\n        ptr0 = passArrayF64ToWasm0(coords, wasm.__wbindgen_malloc);\n        len0 = WASM_VECTOR_LEN;\n        ptr1 = passArray32ToWasm0(ring_lens, wasm.__wbindgen_malloc);\n        len1 = WASM_VECTOR_LEN;\n    } catch (e) {\n        if (ptr1) { wasm.__wbindgen_free(ptr1, len1 * 4, 4); }\n        if (ptr0) { wasm.__wbindgen_free(ptr0, len0 * 8, 8); }\n        throw e;\n    }\n    const ret = wasm.geometrySolidValidate(ptr0, len0, ptr1, len1, val3);\n    if (ret[1]) {\n        throw takeFromExternrefTable0(ret[0]);\n    }\n}\n\n/**\n * @param {number} lat\n * @param {number} lon\n * @param {number} alt\n * @param {number} radius_m\n * @param {number} z\n * @returns {Float64Array}\n */\nfunction geometrySphereCoverSingleIds(lat, lon, alt, radius_m, z) {\n    const ret = wasm.geometrySphereCoverSingleIds(lat, lon, alt, radius_m, z);\n    if (ret[3]) {\n        throw takeFromExternrefTable0(ret[2]);\n    }\n    var v1 = getArrayF64FromWasm0(ret[0], ret[1]).slice();\n    wasm.__wbindgen_free(ret[0], ret[1] * 8, 8);\n    return v1;\n}\n\n/**\n * @param {Float64Array | number[]} coords\n * @returns {number}\n */\nfunction geometryTriangleArea(coords) {\n    const ptr0 = passArrayF64ToWasm0(coords, wasm.__wbindgen_malloc);\n    const len0 = WASM_VECTOR_LEN;\n    const ret = wasm.geometryTriangleArea(ptr0, len0);\n    if (ret[2]) {\n        throw takeFromExternrefTable0(ret[1]);\n    }\n    return ret[0];\n}\n\n/**\n * @param {Float64Array | number[]} coords\n * @param {number} z\n * @returns {Float64Array}\n */\nfunction geometryTriangleCoverSingleIds(coords, z) {\n    const val2 = +z;\n    const ptr0 = passArrayF64ToWasm0(coords, wasm.__wbindgen_malloc);\n    const len0 = WASM_VECTOR_LEN;\n    const ret = wasm.geometryTriangleCoverSingleIds(ptr0, len0, val2);\n    if (ret[3]) {\n        throw takeFromExternrefTable0(ret[2]);\n    }\n    var v3 = getArrayF64FromWasm0(ret[0], ret[1]).slice();\n    wasm.__wbindgen_free(ret[0], ret[1] * 8, 8);\n    return v3;\n}\n\n/**\n * @param {Float64Array | number[]} coords\n * @param {number} radius_m\n * @param {number} z\n * @returns {Float64Array}\n */\nfunction geometryTubeCoverSingleIds(coords, radius_m, z) {\n    const val2 = +radius_m;\n    const val3 = +z;\n    const ptr0 = passArrayF64ToWasm0(coords, wasm.__wbindgen_malloc);\n    const len0 = WASM_VECTOR_LEN;\n    const ret = wasm.geometryTubeCoverSingleIds(ptr0, len0, val2, val3);\n    if (ret[3]) {\n        throw takeFromExternrefTable0(ret[2]);\n    }\n    var v4 = getArrayF64FromWasm0(ret[0], ret[1]).slice();\n    wasm.__wbindgen_free(ret[0], ret[1] * 8, 8);\n    return v4;\n}\n\n/**\n * @param {number} num_threads\n * @returns {Promise<any>}\n */\nfunction initThreadPool(num_threads) {\n    const ret = wasm.initThreadPool(num_threads);\n    return ret;\n}\n\n/**\n * `panic = \"abort\"` \u3067\u306F panic \u304C\u4F4D\u7F6E\u3082\u30E1\u30C3\u30BB\u30FC\u30B8\u3082\u306A\u3044 `unreachable` \u306B\u306A\u308B\u306E\u3067\u3001abort \u306E\u524D\u306B Console \u3078\u51FA\u3059\n */\nfunction start() {\n    wasm.start();\n}\n\nclass wbg_rayon_PoolBuilder {\n    static __wrap(ptr) {\n        const obj = Object.create(wbg_rayon_PoolBuilder.prototype);\n        obj.__wbg_ptr = ptr;\n        wbg_rayon_PoolBuilderFinalization.register(obj, obj.__wbg_ptr, obj);\n        return obj;\n    }\n    __destroy_into_raw() {\n        const ptr = this.__wbg_ptr;\n        this.__wbg_ptr = 0;\n        wbg_rayon_PoolBuilderFinalization.unregister(this);\n        return ptr;\n    }\n    free() {\n        const ptr = this.__destroy_into_raw();\n        wasm.__wbg_wbg_rayon_poolbuilder_free(ptr, 0);\n    }\n    build() {\n        wasm.wbg_rayon_poolbuilder_build(this.__wbg_ptr);\n    }\n    /**\n     * @returns {number}\n     */\n    numThreads() {\n        const ret = wasm.wbg_rayon_poolbuilder_numThreads(this.__wbg_ptr);\n        return ret >>> 0;\n    }\n    /**\n     * @returns {number}\n     */\n    receiver() {\n        const ret = wasm.wbg_rayon_poolbuilder_receiver(this.__wbg_ptr);\n        return ret >>> 0;\n    }\n}\nif (Symbol.dispose) wbg_rayon_PoolBuilder.prototype[Symbol.dispose] = wbg_rayon_PoolBuilder.prototype.free;\n\n/**\n * @param {number} receiver\n */\nfunction wbg_rayon_start_worker(receiver) {\n    wasm.wbg_rayon_start_worker(receiver);\n}\nfunction __wbg_get_imports(memory) {\n    const import0 = {\n        __proto__: null,\n        __wbg_Error_208446807d0d1e30: function(arg0, arg1) {\n            const ret = Error(getStringFromWasm0(arg0, arg1));\n            return ret;\n        },\n        __wbg___wbindgen_boolean_get_4f1baf9a00be3c74: function(arg0) {\n            const v = arg0;\n            const ret = typeof(v) === 'boolean' ? v : undefined;\n            return isLikeNone(ret) ? 0xFFFFFF : ret ? 1 : 0;\n        },\n        __wbg___wbindgen_debug_string_f249a2a76caa9a55: function(arg0, arg1) {\n            const ret = debugString(arg1);\n            const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);\n            const len1 = WASM_VECTOR_LEN;\n            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 1, len1, true);\n            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, ptr1, true);\n        },\n        __wbg___wbindgen_is_function_741ff2bb612836f5: function(arg0) {\n            const ret = typeof(arg0) === 'function';\n            return ret;\n        },\n        __wbg___wbindgen_is_undefined_be5b34249ff1fc15: function(arg0) {\n            const ret = arg0 === undefined;\n            return ret;\n        },\n        __wbg___wbindgen_memory_17a1178bc3328ea3: function() {\n            const ret = wasm.memory;\n            return ret;\n        },\n        __wbg___wbindgen_module_2e98e71e8e96b4ac: function() {\n            const ret = wasmModule;\n            return ret;\n        },\n        __wbg___wbindgen_number_get_934b640d0889af78: function(arg0, arg1) {\n            const obj = arg1;\n            const ret = typeof(obj) === 'number' ? obj : undefined;\n            getDataViewMemory0().setFloat64((arg0 >>> 0) + 8 * 1, isLikeNone(ret) ? 0 : ret, true);\n            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, !isLikeNone(ret), true);\n        },\n        __wbg___wbindgen_rethrow_d953c34c2e20677f: function(arg0) {\n            throw arg0;\n        },\n        __wbg___wbindgen_string_get_7ce8eee7fd327545: function(arg0, arg1) {\n            const obj = arg1;\n            const ret = typeof(obj) === 'string' ? obj : undefined;\n            var ptr1 = isLikeNone(ret) ? 0 : passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);\n            var len1 = WASM_VECTOR_LEN;\n            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 1, len1, true);\n            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, ptr1, true);\n        },\n        __wbg___wbindgen_throw_4c88d8bf264fd984: function(arg0, arg1) {\n            throw new Error(getStringFromWasm0(arg0, arg1));\n        },\n        __wbg__wbg_cb_unref_09736879a3f67559: function(arg0) {\n            arg0._wbg_cb_unref();\n        },\n        __wbg_abort_d3b62653236ec492: function(arg0, arg1) {\n            arg0.abort(arg1);\n        },\n        __wbg_abort_f8d1589eb0c65ee2: function(arg0) {\n            arg0.abort();\n        },\n        __wbg_aborted_31456edf1be00084: function(arg0) {\n            const ret = arg0.aborted;\n            return ret;\n        },\n        __wbg_addEventListener_847fd86b8c33ec43: function() { return handleError(function (arg0, arg1, arg2, arg3) {\n            arg0.addEventListener(getStringFromWasm0(arg1, arg2), arg3);\n        }, arguments); },\n        __wbg_append_ba9a4dc30a0323fd: function() { return handleError(function (arg0, arg1, arg2, arg3, arg4) {\n            arg0.append(getStringFromWasm0(arg1, arg2), getStringFromWasm0(arg3, arg4));\n        }, arguments); },\n        __wbg_arrayBuffer_2c99a9ba14ba536c: function() { return handleError(function (arg0) {\n            const ret = arg0.arrayBuffer();\n            return ret;\n        }, arguments); },\n        __wbg_async_d07a488424b248e8: function(arg0) {\n            const ret = arg0.async;\n            return ret;\n        },\n        __wbg_buffer_0eaa216bac6b8749: function(arg0) {\n            const ret = arg0.buffer;\n            return ret;\n        },\n        __wbg_call_a410eb4b59ed5965: function() { return handleError(function (arg0, arg1, arg2) {\n            const ret = arg0.call(arg1, arg2);\n            return ret;\n        }, arguments); },\n        __wbg_clearTimeout_1daad5c6ee4fcd3b: function(arg0) {\n            const ret = clearTimeout(arg0);\n            return ret;\n        },\n        __wbg_data_6d94f1893c1a6f56: function(arg0) {\n            const ret = arg0.data;\n            return ret;\n        },\n        __wbg_done_57e08d0be6e30c02: function(arg0) {\n            const ret = arg0.done;\n            return ret;\n        },\n        __wbg_entries_fb0b3ba27a6e0bf7: function(arg0) {\n            const ret = arg0.entries();\n            return ret;\n        },\n        __wbg_error_757e9472f8410341: function(arg0, arg1) {\n            let deferred0_0;\n            let deferred0_1;\n            try {\n                deferred0_0 = arg0;\n                deferred0_1 = arg1;\n                console.error(getStringFromWasm0(arg0, arg1));\n            } finally {\n                wasm.__wbindgen_free(deferred0_0, deferred0_1, 1);\n            }\n        },\n        __wbg_fetch_41d29a2b2428e0c7: function(arg0, arg1) {\n            const ret = arg0.fetch(arg1);\n            return ret;\n        },\n        __wbg_fetch_7a37768ab67c5bd8: function(arg0) {\n            const ret = fetch(arg0);\n            return ret;\n        },\n        __wbg_get_d7176cfb76d71114: function(arg0, arg1) {\n            const ret = arg0[arg1 >>> 0];\n            return ret;\n        },\n        __wbg_has_2c4d5cf25ec8c1cf: function() { return handleError(function (arg0, arg1) {\n            const ret = Reflect.has(arg0, arg1);\n            return ret;\n        }, arguments); },\n        __wbg_headers_5fc0106c076eb731: function(arg0) {\n            const ret = arg0.headers;\n            return ret;\n        },\n        __wbg_httpspatialidmap_new: function(arg0) {\n            const ret = HttpSpatialIdMap.__wrap(arg0);\n            return ret;\n        },\n        __wbg_instanceof_Response_5b0b4f7f1daeae51: function(arg0) {\n            let result;\n            try {\n                result = arg0 instanceof Response;\n            } catch (_) {\n                result = false;\n            }\n            const ret = result;\n            return ret;\n        },\n        __wbg_instanceof_Window_5cf453f5639aa1a2: function(arg0) {\n            let result;\n            try {\n                result = arg0 instanceof Window;\n            } catch (_) {\n                result = false;\n            }\n            const ret = result;\n            return ret;\n        },\n        __wbg_isArray_bcf1376d0d732d08: function(arg0) {\n            const ret = Array.isArray(arg0);\n            return ret;\n        },\n        __wbg_length_186163212ffe79c3: function(arg0) {\n            const ret = arg0.length;\n            return ret;\n        },\n        __wbg_new_13de428334042d26: function(arg0) {\n            const ret = new Uint8Array(arg0);\n            return ret;\n        },\n        __wbg_new_277c27c26f94cbc2: function() { return handleError(function () {\n            const ret = new Headers();\n            return ret;\n        }, arguments); },\n        __wbg_new_37eb45aaf5eeb820: function() {\n            const ret = new Array();\n            return ret;\n        },\n        __wbg_new_4416a2fe2fac9c65: function(arg0, arg1) {\n            const ret = new TypeError(getStringFromWasm0(arg0, arg1));\n            return ret;\n        },\n        __wbg_new_5f28518387ad0e34: function() { return handleError(function () {\n            const ret = new AbortController();\n            return ret;\n        }, arguments); },\n        __wbg_new_68957d2a912dfa0a: function(arg0) {\n            const ret = new Int32Array(arg0);\n            return ret;\n        },\n        __wbg_new_8a1847cd91d0d7fb: function(arg0, arg1) {\n            const ret = new RangeError(getStringFromWasm0(arg0, arg1));\n            return ret;\n        },\n        __wbg_new_ba40181b3f24ac80: function(arg0, arg1) {\n            try {\n                var state0 = {a: arg0, b: arg1};\n                var cb0 = (arg0, arg1) => {\n                    const a = state0.a;\n                    state0.a = 0;\n                    try {\n                        return wasm_bindgen_fd573291e4ab663d___convert__closures_____invoke___js_sys_66568a43d4c6a7eb___Function_fn_wasm_bindgen_fd573291e4ab663d___JsValue_____wasm_bindgen_fd573291e4ab663d___sys__Undefined___js_sys_66568a43d4c6a7eb___Function_fn_wasm_bindgen_fd573291e4ab663d___JsValue_____wasm_bindgen_fd573291e4ab663d___sys__Undefined_______true_(a, state0.b, arg0, arg1);\n                    } finally {\n                        state0.a = a;\n                    }\n                };\n                const ret = new Promise(cb0);\n                return ret;\n            } finally {\n                state0.a = 0;\n            }\n        },\n        __wbg_new_bb74001155cb8ca8: function() {\n            const ret = new Error();\n            return ret;\n        },\n        __wbg_new_cd4348290afae586: function() {\n            const ret = new Object();\n            return ret;\n        },\n        __wbg_new_from_slice_3512352010266e02: function(arg0, arg1) {\n            const ret = new Uint32Array(getArrayU32FromWasm0(arg0, arg1));\n            return ret;\n        },\n        __wbg_new_from_slice_aaf85a9746711968: function(arg0, arg1) {\n            const ret = new Float64Array(getArrayF64FromWasm0(arg0, arg1));\n            return ret;\n        },\n        __wbg_new_from_slice_b8daf545a41c6aa0: function(arg0, arg1) {\n            const ret = new Uint8Array(getArrayU8FromWasm0(arg0, arg1));\n            return ret;\n        },\n        __wbg_new_typed_e09da9dae6ee5935: function(arg0, arg1) {\n            try {\n                var state0 = {a: arg0, b: arg1};\n                var cb0 = (arg0, arg1) => {\n                    const a = state0.a;\n                    state0.a = 0;\n                    try {\n                        return wasm_bindgen_fd573291e4ab663d___convert__closures_____invoke___js_sys_66568a43d4c6a7eb___Function_fn_wasm_bindgen_fd573291e4ab663d___JsValue_____wasm_bindgen_fd573291e4ab663d___sys__Undefined___js_sys_66568a43d4c6a7eb___Function_fn_wasm_bindgen_fd573291e4ab663d___JsValue_____wasm_bindgen_fd573291e4ab663d___sys__Undefined_______true_(a, state0.b, arg0, arg1);\n                    } finally {\n                        state0.a = a;\n                    }\n                };\n                const ret = new Promise(cb0);\n                return ret;\n            } finally {\n                state0.a = 0;\n            }\n        },\n        __wbg_new_with_str_and_init_d9f6b5611184e16b: function() { return handleError(function (arg0, arg1, arg2) {\n            const ret = new Request(getStringFromWasm0(arg0, arg1), arg2);\n            return ret;\n        }, arguments); },\n        __wbg_new_worker_ab40b804322ae831: function(arg0, arg1) {\n            const ret = new Worker(getStringFromWasm0(arg0, arg1));\n            return ret;\n        },\n        __wbg_next_af5ac6a08bb0a717: function() { return handleError(function (arg0) {\n            const ret = arg0.next();\n            return ret;\n        }, arguments); },\n        __wbg_of_4cc373bef1f715a4: function(arg0, arg1, arg2) {\n            const ret = Array.of(arg0, arg1, arg2);\n            return ret;\n        },\n        __wbg_of_e7ea0fcd535c1444: function(arg0, arg1) {\n            const ret = Array.of(arg0, arg1);\n            return ret;\n        },\n        __wbg_postMessage_a8a190b3536a4954: function() { return handleError(function (arg0, arg1) {\n            arg0.postMessage(arg1);\n        }, arguments); },\n        __wbg_prototypesetcall_13162965d1fe7aa3: function(arg0, arg1, arg2) {\n            Uint8Array.prototype.set.call(getArrayU8FromWasm0(arg0, arg1), arg2);\n        },\n        __wbg_push_c9f4893fc209f768: function(arg0, arg1) {\n            const ret = arg0.push(arg1);\n            return ret;\n        },\n        __wbg_queueMicrotask_1e8503a8a690f0a3: function(arg0) {\n            const ret = arg0.queueMicrotask;\n            return ret;\n        },\n        __wbg_queueMicrotask_4a1a4d8dd332373b: function(arg0) {\n            queueMicrotask(arg0);\n        },\n        __wbg_reason_ebc3432467af6eae: function(arg0) {\n            const ret = arg0.reason;\n            return ret;\n        },\n        __wbg_removeEventListener_4e20bd5fac3de092: function() { return handleError(function (arg0, arg1, arg2, arg3) {\n            arg0.removeEventListener(getStringFromWasm0(arg1, arg2), arg3);\n        }, arguments); },\n        __wbg_resolve_dbf78ab4942478b0: function(arg0) {\n            const ret = Promise.resolve(arg0);\n            return ret;\n        },\n        __wbg_setTimeout_b4a9096784635514: function(arg0, arg1) {\n            const ret = setTimeout(arg0, arg1);\n            return ret;\n        },\n        __wbg_set_2793479888329cb6: function() { return handleError(function (arg0, arg1, arg2) {\n            const ret = Reflect.set(arg0, arg1, arg2);\n            return ret;\n        }, arguments); },\n        __wbg_set_body_877d5251e78ca815: function(arg0, arg1) {\n            arg0.body = arg1;\n        },\n        __wbg_set_cache_7a23201e29cbd632: function(arg0, arg1) {\n            arg0.cache = __wbindgen_enum_RequestCache[arg1];\n        },\n        __wbg_set_credentials_bb5277b4006149d4: function(arg0, arg1) {\n            arg0.credentials = __wbindgen_enum_RequestCredentials[arg1];\n        },\n        __wbg_set_headers_6d75a7df4eb22716: function(arg0, arg1) {\n            arg0.headers = arg1;\n        },\n        __wbg_set_method_639e69af35614d36: function(arg0, arg1, arg2) {\n            arg0.method = getStringFromWasm0(arg1, arg2);\n        },\n        __wbg_set_mode_07e051ad8b4e2126: function(arg0, arg1) {\n            arg0.mode = __wbindgen_enum_RequestMode[arg1];\n        },\n        __wbg_set_onmessage_2c118f9979657ab3: function(arg0, arg1) {\n            arg0.onmessage = arg1;\n        },\n        __wbg_set_referrer_413a47ffe5e2e157: function(arg0, arg1, arg2) {\n            arg0.referrer = getStringFromWasm0(arg1, arg2);\n        },\n        __wbg_set_referrer_policy_f3e837a21403cf06: function(arg0, arg1) {\n            arg0.referrerPolicy = __wbindgen_enum_ReferrerPolicy[arg1];\n        },\n        __wbg_set_signal_0b2eee78907e5ba7: function(arg0, arg1) {\n            arg0.signal = arg1;\n        },\n        __wbg_signal_fac908876f45725d: function(arg0) {\n            const ret = arg0.signal;\n            return ret;\n        },\n        __wbg_spatialidmap_new: function(arg0) {\n            const ret = SpatialIdMap.__wrap(arg0);\n            return ret;\n        },\n        __wbg_spatialidset_new: function(arg0) {\n            const ret = SpatialIdSet.__wrap(arg0);\n            return ret;\n        },\n        __wbg_stack_575c4e0918581b9c: function(arg0, arg1) {\n            const ret = arg1.stack;\n            const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);\n            const len1 = WASM_VECTOR_LEN;\n            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 1, len1, true);\n            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, ptr1, true);\n        },\n        __wbg_startWorkers_8b582d57e92bd2d4: function(arg0, arg1, arg2) {\n            const ret = startWorkers(arg0, arg1, wbg_rayon_PoolBuilder.__wrap(arg2));\n            return ret;\n        },\n        __wbg_static_accessor_GLOBAL_THIS_003ee833af9699fc: function() {\n            const ret = typeof globalThis === 'undefined' ? undefined : globalThis;\n            return isLikeNone(ret) ? 0 : addToExternrefTable0(ret);\n        },\n        __wbg_static_accessor_GLOBAL_e4293fb22cbe77da: function() {\n            const ret = typeof global === 'undefined' ? undefined : global;\n            return isLikeNone(ret) ? 0 : addToExternrefTable0(ret);\n        },\n        __wbg_static_accessor_SELF_53bb20457401453d: function() {\n            const ret = typeof self === 'undefined' ? undefined : self;\n            return isLikeNone(ret) ? 0 : addToExternrefTable0(ret);\n        },\n        __wbg_static_accessor_WINDOW_b5e0810bfecb7feb: function() {\n            const ret = typeof window === 'undefined' ? undefined : window;\n            return isLikeNone(ret) ? 0 : addToExternrefTable0(ret);\n        },\n        __wbg_status_cb85b6c8d1769fa1: function(arg0) {\n            const ret = arg0.status;\n            return ret;\n        },\n        __wbg_then_3a4f899454bcf8c9: function(arg0, arg1) {\n            const ret = arg0.then(arg1);\n            return ret;\n        },\n        __wbg_then_656f253a5dd7d8ea: function(arg0, arg1, arg2) {\n            const ret = arg0.then(arg1, arg2);\n            return ret;\n        },\n        __wbg_then_e3f7f2d365708be8: function(arg0, arg1) {\n            const ret = arg0.then(arg1);\n            return ret;\n        },\n        __wbg_url_9fadea28ec624f1d: function(arg0, arg1) {\n            const ret = arg1.url;\n            const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);\n            const len1 = WASM_VECTOR_LEN;\n            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 1, len1, true);\n            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, ptr1, true);\n        },\n        __wbg_value_bfe4d7d3c9cebaa6: function(arg0) {\n            const ret = arg0.value;\n            return ret;\n        },\n        __wbg_value_e0f328965e184931: function(arg0) {\n            const ret = arg0.value;\n            return ret;\n        },\n        __wbg_waitAsync_44d21aa5306efd6b: function() {\n            const ret = Atomics.waitAsync;\n            return ret;\n        },\n        __wbg_waitAsync_8fcbe0cb448a7f98: function(arg0, arg1, arg2) {\n            const ret = Atomics.waitAsync(arg0, arg1 >>> 0, arg2);\n            return ret;\n        },\n        __wbindgen_generic_0000000000000001: function(arg0, arg1) {\n            // Cast intrinsic for `Closure(Closure { owned: true, function: Function { arguments: [Externref], shim_idx: 135, ret: Result(Unit), inner_ret: Some(Result(Unit)) }, mutable: true }) -> Externref`.\n            const ret = makeMutClosure(arg0, arg1, wasm_bindgen_fd573291e4ab663d___convert__closures_____invoke___wasm_bindgen_fd573291e4ab663d___JsValue__core_2db2046deebb0bd4___result__Result_____wasm_bindgen_fd573291e4ab663d___JsError___true_);\n            return ret;\n        },\n        __wbindgen_generic_0000000000000002: function(arg0, arg1) {\n            // Cast intrinsic for `Closure(Closure { owned: true, function: Function { arguments: [Externref], shim_idx: 84, ret: Unit, inner_ret: Some(Unit) }, mutable: true }) -> Externref`.\n            const ret = makeMutClosure(arg0, arg1, wasm_bindgen_fd573291e4ab663d___convert__closures_____invoke___wasm_bindgen_fd573291e4ab663d___JsValue______true_);\n            return ret;\n        },\n        __wbindgen_generic_0000000000000003: function(arg0, arg1) {\n            // Cast intrinsic for `Closure(Closure { owned: true, function: Function { arguments: [], shim_idx: 123, ret: Unit, inner_ret: Some(Unit) }, mutable: true }) -> Externref`.\n            const ret = makeMutClosure(arg0, arg1, wasm_bindgen_fd573291e4ab663d___convert__closures_____invoke_______true_);\n            return ret;\n        },\n        __wbindgen_generic_0000000000000004: function(arg0) {\n            // Cast intrinsic for `F64 -> Externref`.\n            const ret = arg0;\n            return ret;\n        },\n        __wbindgen_generic_0000000000000005: function(arg0, arg1) {\n            // Cast intrinsic for `Ref(String) -> Externref`.\n            const ret = getStringFromWasm0(arg0, arg1);\n            return ret;\n        },\n        __wbindgen_init_externref_table: function() {\n            const table = wasm.__wbindgen_externrefs;\n            table.set(0, undefined);\n            table.set(1024, undefined);\n            table.set(1025, null);\n            table.set(1026, true);\n            table.set(1027, false);\n        },\n        __wbindgen_link_bdfdbb5f216b9442: function(arg0) {\n            const val = `onmessage = function (ev) {\n                let [ia, index, value] = ev.data;\n                ia = new Int32Array(ia.buffer);\n                let result = Atomics.wait(ia, index, value);\n                postMessage(result);\n            };\n            `;\n            const ret = typeof URL.createObjectURL === 'undefined' ? \"data:application/javascript,\" + encodeURIComponent(val) : URL.createObjectURL(new Blob([val], { type: \"text/javascript\" }));\n            const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);\n            const len1 = WASM_VECTOR_LEN;\n            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 1, len1, true);\n            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, ptr1, true);\n        },\n        memory: memory || new WebAssembly.Memory({initial:21,maximum:16384,shared:true}),\n    };\n    return {\n        __proto__: null,\n        \"./spatial_id_bg.js\": import0,\n    };\n}\n\nfunction wasm_bindgen_fd573291e4ab663d___convert__closures_____invoke_______true_(arg0, arg1) {\n    wasm.wasm_bindgen_fd573291e4ab663d___convert__closures_____invoke_______true_(arg0, arg1);\n}\n\nfunction wasm_bindgen_fd573291e4ab663d___convert__closures_____invoke___wasm_bindgen_fd573291e4ab663d___JsValue______true_(arg0, arg1, arg2) {\n    wasm.wasm_bindgen_fd573291e4ab663d___convert__closures_____invoke___wasm_bindgen_fd573291e4ab663d___JsValue______true_(arg0, arg1, arg2);\n}\n\nfunction wasm_bindgen_fd573291e4ab663d___convert__closures_____invoke___wasm_bindgen_fd573291e4ab663d___JsValue__core_2db2046deebb0bd4___result__Result_____wasm_bindgen_fd573291e4ab663d___JsError___true_(arg0, arg1, arg2) {\n    const ret = wasm.wasm_bindgen_fd573291e4ab663d___convert__closures_____invoke___wasm_bindgen_fd573291e4ab663d___JsValue__core_2db2046deebb0bd4___result__Result_____wasm_bindgen_fd573291e4ab663d___JsError___true_(arg0, arg1, arg2);\n    if (ret[1]) {\n        throw takeFromExternrefTable0(ret[0]);\n    }\n}\n\nfunction wasm_bindgen_fd573291e4ab663d___convert__closures_____invoke___js_sys_66568a43d4c6a7eb___Function_fn_wasm_bindgen_fd573291e4ab663d___JsValue_____wasm_bindgen_fd573291e4ab663d___sys__Undefined___js_sys_66568a43d4c6a7eb___Function_fn_wasm_bindgen_fd573291e4ab663d___JsValue_____wasm_bindgen_fd573291e4ab663d___sys__Undefined_______true_(arg0, arg1, arg2, arg3) {\n    wasm.wasm_bindgen_fd573291e4ab663d___convert__closures_____invoke___js_sys_66568a43d4c6a7eb___Function_fn_wasm_bindgen_fd573291e4ab663d___JsValue_____wasm_bindgen_fd573291e4ab663d___sys__Undefined___js_sys_66568a43d4c6a7eb___Function_fn_wasm_bindgen_fd573291e4ab663d___JsValue_____wasm_bindgen_fd573291e4ab663d___sys__Undefined_______true_(arg0, arg1, arg2, arg3);\n}\n\n\nconst __wbindgen_enum_ReferrerPolicy = [\"\", \"no-referrer\", \"no-referrer-when-downgrade\", \"origin\", \"origin-when-cross-origin\", \"unsafe-url\", \"same-origin\", \"strict-origin\", \"strict-origin-when-cross-origin\"];\n\n\nconst __wbindgen_enum_RequestCache = [\"default\", \"no-store\", \"reload\", \"no-cache\", \"force-cache\", \"only-if-cached\"];\n\n\nconst __wbindgen_enum_RequestCredentials = [\"omit\", \"same-origin\", \"include\"];\n\n\nconst __wbindgen_enum_RequestMode = [\"same-origin\", \"no-cors\", \"cors\", \"navigate\"];\nconst HttpIterFinalization = (typeof FinalizationRegistry === 'undefined')\n    ? { register: () => {}, unregister: () => {} }\n    : new FinalizationRegistry(ptr => wasm.__wbg_httpiter_free(ptr, 1));\nconst HttpSpatialIdMapFinalization = (typeof FinalizationRegistry === 'undefined')\n    ? { register: () => {}, unregister: () => {} }\n    : new FinalizationRegistry(ptr => wasm.__wbg_httpspatialidmap_free(ptr, 1));\nconst QueryFinalization = (typeof FinalizationRegistry === 'undefined')\n    ? { register: () => {}, unregister: () => {} }\n    : new FinalizationRegistry(ptr => wasm.__wbg_query_free(ptr, 1));\nconst SpatialIdMapFinalization = (typeof FinalizationRegistry === 'undefined')\n    ? { register: () => {}, unregister: () => {} }\n    : new FinalizationRegistry(ptr => wasm.__wbg_spatialidmap_free(ptr, 1));\nconst SpatialIdSetFinalization = (typeof FinalizationRegistry === 'undefined')\n    ? { register: () => {}, unregister: () => {} }\n    : new FinalizationRegistry(ptr => wasm.__wbg_spatialidset_free(ptr, 1));\nconst wbg_rayon_PoolBuilderFinalization = (typeof FinalizationRegistry === 'undefined')\n    ? { register: () => {}, unregister: () => {} }\n    : new FinalizationRegistry(ptr => wasm.__wbg_wbg_rayon_poolbuilder_free(ptr, 1));\n\nfunction addToExternrefTable0(obj) {\n    const idx = wasm.__externref_table_alloc();\n    wasm.__wbindgen_externrefs.set(idx, obj);\n    return idx;\n}\n\nfunction _assertClass(instance, klass) {\n    if (!(instance instanceof klass)) {\n        throw new Error(`expected instance of ${klass.name}`);\n    }\n}\n\nconst CLOSURE_DTORS = (typeof FinalizationRegistry === 'undefined')\n    ? { register: () => {}, unregister: () => {} }\n    : new FinalizationRegistry(state => wasm.__wbindgen_destroy_closure(state.a, state.b));\n\nfunction debugString(val) {\n    switch (typeof val) {\n        // primitive types\n        case 'number':\n        case 'boolean':\n        case 'undefined':\n        return `${val}`;\n        case 'string':\n        return JSON.stringify(val);\n        case 'bigint':\n        return `${val}n`;\n        case 'symbol':\n        return val.description !== undefined\n            ? `Symbol(${val.description})`\n            : 'Symbol';\n        case 'function':\n        return typeof val.name === 'string' && val.name !== ''\n            ? `Function(${val.name})`\n            : 'Function';\n        case 'object': {\n            if (val === null) {\n                return 'null';\n            }\n            // objects\n            if (Array.isArray(val)) {\n                return '[' + Array.from(val, debugString).join(', ') + ']';\n            }\n            // errors\n            if (val instanceof Error) {\n                return `${val.name}: ${val.message}\\n${val.stack}`;\n            }\n\n            const toStringOutput = toString.call(val);\n            // Test for built-in\n            const className = /\\[object ([^\\]]+)\\]/.exec(toStringOutput)?.[1];\n\n            // Failed to match the standard '[object ClassName]'\n            if (className === undefined) {\n                return toStringOutput;\n            }\n            if (className === 'Object') {\n                // we're a user defined class or Object\n                // JSON.stringify avoids problems with cycles, and is generally much\n                // easier than looping through ownProperties of `val`.\n                try {\n                    return 'Object(' + JSON.stringify(val) + ')';\n                } catch (_) {\n                    return 'Object';\n                }\n            }\n            // TODO we could test for more things here, like `Set`s and `Map`s.\n            return className;\n        }\n        // Per MDN: 'This list of values is exhaustive.'\n        // https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Operators/typeof#description\n    }\n}\n\nfunction getArrayF64FromWasm0(ptr, len) {\n    ptr = ptr >>> 0;\n    return getFloat64ArrayMemory0().subarray(ptr / 8, ptr / 8 + len);\n}\n\nfunction getArrayU32FromWasm0(ptr, len) {\n    ptr = ptr >>> 0;\n    return getUint32ArrayMemory0().subarray(ptr / 4, ptr / 4 + len);\n}\n\nfunction getArrayU8FromWasm0(ptr, len) {\n    ptr = ptr >>> 0;\n    return getUint8ArrayMemory0().subarray(ptr / 1, ptr / 1 + len);\n}\n\nlet cachedDataViewMemory0 = null;\nfunction getDataViewMemory0() {\n    if (cachedDataViewMemory0 === null || cachedDataViewMemory0.buffer !== wasm.memory.buffer) {\n        cachedDataViewMemory0 = new DataView(wasm.memory.buffer);\n    }\n    return cachedDataViewMemory0;\n}\n\nlet cachedFloat64ArrayMemory0 = null;\nfunction getFloat64ArrayMemory0() {\n    if (cachedFloat64ArrayMemory0 === null || cachedFloat64ArrayMemory0.buffer !== wasm.memory.buffer) {\n        cachedFloat64ArrayMemory0 = new Float64Array(wasm.memory.buffer);\n    }\n    return cachedFloat64ArrayMemory0;\n}\n\nfunction getStringFromWasm0(ptr, len) {\n    ptr = ptr >>> 0;\n    return decodeText(getUint8ArrayMemory0().subarray(ptr, ptr + len));\n}\n\nlet cachedUint32ArrayMemory0 = null;\nfunction getUint32ArrayMemory0() {\n    if (cachedUint32ArrayMemory0 === null || cachedUint32ArrayMemory0.buffer !== wasm.memory.buffer) {\n        cachedUint32ArrayMemory0 = new Uint32Array(wasm.memory.buffer);\n    }\n    return cachedUint32ArrayMemory0;\n}\n\nlet cachedUint8ArrayMemory0 = null;\nfunction getUint8ArrayMemory0() {\n    if (cachedUint8ArrayMemory0 === null || cachedUint8ArrayMemory0.buffer !== wasm.memory.buffer) {\n        cachedUint8ArrayMemory0 = new Uint8Array(wasm.memory.buffer);\n    }\n    return cachedUint8ArrayMemory0;\n}\n\nfunction handleError(f, args) {\n    try {\n        return f.apply(this, args);\n    } catch (e) {\n        const idx = addToExternrefTable0(e);\n        wasm.__wbindgen_exn_store(idx);\n    }\n}\n\nfunction isLikeNone(x) {\n    return x === undefined || x === null;\n}\n\nfunction makeMutClosure(arg0, arg1, f) {\n    const state = { a: arg0, b: arg1, cnt: 1 };\n    const real = (...args) => {\n\n        // First up with a closure we increment the internal reference\n        // count. This ensures that the Rust closure environment won't\n        // be deallocated while we're invoking it.\n        state.cnt++;\n        const a = state.a;\n        state.a = 0;\n        try {\n            return f(a, state.b, ...args);\n        } finally {\n            state.a = a;\n            real._wbg_cb_unref();\n        }\n    };\n    real._wbg_cb_unref = () => {\n        if (--state.cnt === 0) {\n            wasm.__wbindgen_destroy_closure(state.a, state.b);\n            state.a = 0;\n            CLOSURE_DTORS.unregister(state);\n        }\n    };\n    CLOSURE_DTORS.register(real, state, state);\n    return real;\n}\n\nfunction passArray32ToWasm0(arg, malloc) {\n    const ptr = malloc(arg.length * 4, 4) >>> 0;\n    getUint32ArrayMemory0().set(arg, ptr / 4);\n    WASM_VECTOR_LEN = arg.length;\n    return ptr;\n}\n\nfunction passArrayF64ToWasm0(arg, malloc) {\n    const ptr = malloc(arg.length * 8, 8) >>> 0;\n    getFloat64ArrayMemory0().set(arg, ptr / 8);\n    WASM_VECTOR_LEN = arg.length;\n    return ptr;\n}\n\nfunction passArrayJsValueToWasm0(array, malloc) {\n    const ptr = malloc(array.length * 4, 4) >>> 0;\n    for (let i = 0; i < array.length; i++) {\n        const add = addToExternrefTable0(array[i]);\n        getDataViewMemory0().setUint32(ptr + 4 * i, add, true);\n    }\n    WASM_VECTOR_LEN = array.length;\n    return ptr;\n}\n\nfunction passStringToWasm0(arg, malloc, realloc) {\n    if (realloc === undefined) {\n        const buf = cachedTextEncoder.encode(arg);\n        const ptr = malloc(buf.length, 1) >>> 0;\n        getUint8ArrayMemory0().subarray(ptr, ptr + buf.length).set(buf);\n        WASM_VECTOR_LEN = buf.length;\n        return ptr;\n    }\n\n    let len = arg.length;\n    let ptr = malloc(len, 1) >>> 0;\n\n    const mem = getUint8ArrayMemory0();\n\n    let offset = 0;\n\n    for (; offset < len; offset++) {\n        const code = arg.charCodeAt(offset);\n        if (code > 0x7F) break;\n        mem[ptr + offset] = code;\n    }\n    if (offset !== len) {\n        if (offset !== 0) {\n            arg = arg.slice(offset);\n        }\n        ptr = realloc(ptr, len, len = offset + arg.length * 3, 1) >>> 0;\n        const view = getUint8ArrayMemory0().subarray(ptr + offset, ptr + len);\n        const ret = cachedTextEncoder.encodeInto(arg, view);\n\n        offset += ret.written;\n        ptr = realloc(ptr, len, offset, 1) >>> 0;\n    }\n\n    WASM_VECTOR_LEN = offset;\n    return ptr;\n}\n\nfunction takeFromExternrefTable0(idx) {\n    const value = wasm.__wbindgen_externrefs.get(idx);\n    wasm.__externref_table_dealloc(idx);\n    return value;\n}\n\nlet cachedTextDecoder = (typeof TextDecoder !== 'undefined' ? new TextDecoder('utf-8', { ignoreBOM: true }) : undefined);\nif (cachedTextDecoder) cachedTextDecoder.decode();\n\nconst MAX_SAFARI_DECODE_BYTES = 2146435072;\nlet numBytesDecoded = 0;\nfunction decodeText(bytes) {\n    numBytesDecoded += bytes.length;\n    if (numBytesDecoded >= MAX_SAFARI_DECODE_BYTES) {\n        cachedTextDecoder = new TextDecoder('utf-8', { ignoreBOM: true });\n        cachedTextDecoder.decode();\n        numBytesDecoded = bytes.length;\n    }\n    return cachedTextDecoder.decode(bytes.slice());\n}\n\nconst cachedTextEncoder = (typeof TextEncoder !== 'undefined' ? new TextEncoder() : undefined);\n\nif (cachedTextEncoder) {\n    cachedTextEncoder.encodeInto = function (arg, view) {\n        const buf = cachedTextEncoder.encode(arg);\n        view.set(buf);\n        return {\n            read: arg.length,\n            written: buf.length\n        };\n    };\n}\n\nlet WASM_VECTOR_LEN = 0;\n\nlet wasmModule, wasmInstance, wasm;\nfunction __wbg_finalize_init(instance, module, thread_stack_size) {\n    wasmInstance = instance;\n    wasm = instance.exports;\n    wasmModule = module;\n    cachedDataViewMemory0 = null;\n    cachedFloat64ArrayMemory0 = null;\n    cachedUint32ArrayMemory0 = null;\n    cachedUint8ArrayMemory0 = null;\n    if (typeof thread_stack_size !== 'undefined' && (typeof thread_stack_size !== 'number' || thread_stack_size === 0 || thread_stack_size % 65536 !== 0)) {\n        throw new Error('invalid stack size');\n    }\n\n    wasm.__wbindgen_start(thread_stack_size);\n    return wasm;\n}\n\nasync function __wbg_load(module, imports) {\n    if (typeof Response === 'function' && module instanceof Response) {\n        if (!module.ok) {\n            throw new Error(`failed to fetch Wasm: ${module.status} ${module.statusText} fetching '${module.url}'`);\n        }\n\n        if (typeof WebAssembly.instantiateStreaming === 'function') {\n            try {\n                return await WebAssembly.instantiateStreaming(module, imports);\n            } catch (e) {\n                const validResponse = expectedResponseType(module.type);\n\n                if (validResponse && module.headers.get('Content-Type') !== 'application/wasm') {\n                    console.warn(\"`WebAssembly.instantiateStreaming` failed because your server does not serve Wasm with `application/wasm` MIME type. Falling back to `WebAssembly.instantiate` which is slower. Original error:\\n\", e);\n\n                } else { throw e; }\n            }\n        }\n\n        const bytes = await module.arrayBuffer();\n        return await WebAssembly.instantiate(bytes, imports);\n    } else {\n        const instance = await WebAssembly.instantiate(module, imports);\n\n        if (instance instanceof WebAssembly.Instance) {\n            return { instance, module };\n        } else {\n            return instance;\n        }\n    }\n\n    function expectedResponseType(type) {\n        switch (type) {\n            case 'basic': case 'cors': case 'default': return true;\n        }\n        return false;\n    }\n}\n\nfunction initSync(module, memory) {\n    if (wasm !== undefined) return wasm;\n\n    let thread_stack_size\n    if (module !== undefined) {\n        if (Object.getPrototypeOf(module) === Object.prototype) {\n            ({module, memory, thread_stack_size} = module)\n        } else {\n            console.warn('using deprecated parameters for `initSync()`; pass a single object instead')\n        }\n    }\n\n    const imports = __wbg_get_imports(memory);\n    if (!(module instanceof WebAssembly.Module)) {\n        module = new WebAssembly.Module(module);\n    }\n    const instance = new WebAssembly.Instance(module, imports);\n    return __wbg_finalize_init(instance, module, thread_stack_size);\n}\n\nlet __wbg_init_promise;\nasync function __wbg_init(module_or_path, memory) {\n    if (wasm !== undefined) return wasm;\n    if (__wbg_init_promise === undefined) {\n        __wbg_init_promise = __wbg_init_once(module_or_path, memory);\n        __wbg_init_promise.catch(() => { __wbg_init_promise = undefined; });\n    }\n    return __wbg_init_promise;\n}\n\nasync function __wbg_init_once(module_or_path, memory) {\n    let thread_stack_size\n    if (module_or_path !== undefined) {\n        if (Object.getPrototypeOf(module_or_path) === Object.prototype) {\n            ({module_or_path, memory, thread_stack_size} = module_or_path)\n        } else {\n            console.warn('using deprecated parameters for the initialization function; pass a single object instead')\n        }\n    }\n\n\n    const imports = __wbg_get_imports(memory);\n\n    if (typeof module_or_path === 'string' || (typeof Request === 'function' && module_or_path instanceof Request) || (typeof URL === 'function' && module_or_path instanceof URL)) {\n        module_or_path = fetch(module_or_path);\n    }\n\n    const { instance, module } = await __wbg_load(await module_or_path, imports);\n\n    return __wbg_finalize_init(instance, module, thread_stack_size);\n}\n\n\n";
var worker_script_default = workerScript;

// src/wasm/parallelWorker.ts
var READY_MESSAGE = "wasm_bindgen_worker_ready";
var activeWorkers = [];
function buildNodeWorkerCode() {
  return `${worker_script_default}
const { parentPort } = require("node:worker_threads");
parentPort.once("message", async ({ init, receiver }) => {
  await __wbg_init(init);
  parentPort.postMessage(${JSON.stringify(READY_MESSAGE)});
  // wbg_rayon_start_worker \u304C Atomics.wait \u3067\u6C38\u7D9A\u5F85\u6A5F\u306B\u5165\u308B\u524D\u306B\u53C2\u7167\u3092\u5916\u3059\u3002
  parentPort.unref?.();
  wbg_rayon_start_worker(receiver);
});
`;
}
function buildWebWorkerCode() {
  return `${worker_script_default}
self.addEventListener(
  "message",
  async ({ data: { init, receiver } }) => {
    await __wbg_init(init);
    self.postMessage(${JSON.stringify(READY_MESSAGE)});
    wbg_rayon_start_worker(receiver);
  },
  { once: true },
);
`;
}
async function loadNodeWorkerThreads() {
  const proc = globalThis.process;
  const builtin = _optionalChain([proc, 'optionalAccess', _2 => _2.getBuiltinModule, 'optionalCall', _3 => _3("node:worker_threads")]);
  if (builtin !== void 0) return builtin;
  if (_optionalChain([proc, 'optionalAccess', _4 => _4.versions, 'optionalAccess', _5 => _5.node]) !== void 0) {
    const specifier = ["node", "worker_threads"].join(":");
    return await Promise.resolve().then(() => _interopRequireWildcard(require(
      /* @vite-ignore */
      specifier
    )));
  }
  return void 0;
}
async function spawnNodeWorkers(WorkerCtor, count, initPayload) {
  const code = buildNodeWorkerCode();
  const spawned = [];
  try {
    return await Promise.all(
      Array.from({ length: count }, () => {
        const worker = new WorkerCtor(code, { eval: true });
        spawned.push(worker);
        worker.unref();
        return new Promise((resolve, reject) => {
          const onMessage = (data) => {
            if (data !== READY_MESSAGE) return;
            worker.off("message", onMessage);
            worker.off("error", reject);
            resolve(worker);
          };
          worker.on("message", onMessage);
          worker.once("error", reject);
          worker.postMessage(initPayload);
        });
      })
    );
  } catch (err) {
    for (const worker of spawned) void worker.terminate();
    throw err;
  }
}
async function spawnWebWorkers(count, initPayload) {
  const url = URL.createObjectURL(
    new Blob([buildWebWorkerCode()], { type: "text/javascript" })
  );
  const spawned = [];
  try {
    return await Promise.all(
      Array.from({ length: count }, () => {
        const worker = new Worker(url, { type: "module" });
        spawned.push(worker);
        return new Promise((resolve, reject) => {
          const onMessage = (event) => {
            if (event.data !== READY_MESSAGE) return;
            worker.removeEventListener("message", onMessage);
            worker.removeEventListener("error", onError);
            resolve(worker);
          };
          const onError = (event) => {
            worker.removeEventListener("message", onMessage);
            reject(
              event.error instanceof Error ? event.error : new Error(event.message || "worker initialization failed")
            );
          };
          worker.addEventListener("message", onMessage);
          worker.addEventListener("error", onError, { once: true });
          worker.postMessage(initPayload);
        });
      })
    );
  } catch (err) {
    for (const worker of spawned) worker.terminate();
    throw err;
  } finally {
    URL.revokeObjectURL(url);
  }
}
async function startWorkers(module, memory, builder) {
  const count = builder.numThreads();
  if (count <= 0) {
    throw new RangeError("threads must be positive");
  }
  const initPayload = {
    init: { module_or_path: module, memory },
    receiver: builder.receiver()
  };
  const nodeWorkers = await loadNodeWorkerThreads();
  if (nodeWorkers !== void 0) {
    activeWorkers.push(
      ...await spawnNodeWorkers(nodeWorkers.Worker, count, initPayload)
    );
  } else if (typeof Worker !== "undefined") {
    activeWorkers.push(...await spawnWebWorkers(count, initPayload));
  } else {
    throw new Error("worker threads are not available in this environment");
  }
  builder.build();
}

// src/wasm/gen-parallel/spatial_id.js
var HttpIter = class _HttpIter {
  static __wrap(ptr) {
    const obj = Object.create(_HttpIter.prototype);
    obj.__wbg_ptr = ptr;
    HttpIterFinalization.register(obj, obj.__wbg_ptr, obj);
    return obj;
  }
  __destroy_into_raw() {
    const ptr = this.__wbg_ptr;
    this.__wbg_ptr = 0;
    HttpIterFinalization.unregister(this);
    return ptr;
  }
  free() {
    const ptr = this.__destroy_into_raw();
    wasm.__wbg_httpiter_free(ptr, 0);
  }
  /**
   * 次のまとまりを `[ID の数値列, 値の配列]` で返す。終わったら `undefined` を返す。
   * @returns {Promise<[Float64Array, unknown[]] | undefined>}
   */
  next() {
    const ret = wasm.httpiter_next(this.__wbg_ptr);
    return ret;
  }
};
if (Symbol.dispose) HttpIter.prototype[Symbol.dispose] = HttpIter.prototype.free;
var HttpSpatialIdMap = class _HttpSpatialIdMap {
  static __wrap(ptr) {
    const obj = Object.create(_HttpSpatialIdMap.prototype);
    obj.__wbg_ptr = ptr;
    HttpSpatialIdMapFinalization.register(obj, obj.__wbg_ptr, obj);
    return obj;
  }
  __destroy_into_raw() {
    const ptr = this.__wbg_ptr;
    this.__wbg_ptr = 0;
    HttpSpatialIdMapFinalization.unregister(this);
    return ptr;
  }
  free() {
    const ptr = this.__destroy_into_raw();
    wasm.__wbg_httpspatialidmap_free(ptr, 0);
  }
  /**
   * @returns {Promise<number>}
   */
  count() {
    const ret = wasm.httpspatialidmap_count(this.__wbg_ptr);
    return ret;
  }
  /**
   * @param {Float64Array | number[]} id
   * @returns {Promise<[Float64Array, unknown[]]>}
   */
  getOverlapping(id) {
    const ptr0 = passArrayF64ToWasm0(id, wasm.__wbindgen_malloc);
    const len0 = WASM_VECTOR_LEN;
    const ret = wasm.httpspatialidmap_getOverlapping(this.__wbg_ptr, ptr0, len0);
    if (ret[2]) {
      throw takeFromExternrefTable0(ret[1]);
    }
    return takeFromExternrefTable0(ret[0]);
  }
  /**
   * @param {Float64Array | number[]} id
   * @returns {Promise<[Float64Array, unknown[]]>}
   */
  get(id) {
    const ptr0 = passArrayF64ToWasm0(id, wasm.__wbindgen_malloc);
    const len0 = WASM_VECTOR_LEN;
    const ret = wasm.httpspatialidmap_get(this.__wbg_ptr, ptr0, len0);
    if (ret[2]) {
      throw takeFromExternrefTable0(ret[1]);
    }
    return takeFromExternrefTable0(ret[0]);
  }
  /**
   * @returns {boolean}
   */
  isEmpty() {
    const ret = wasm.httpspatialidmap_isEmpty(this.__wbg_ptr);
    return ret !== 0;
  }
  /**
   * @returns {HttpIter}
   */
  iter() {
    const ret = wasm.httpspatialidmap_iter(this.__wbg_ptr);
    return HttpIter.__wrap(ret);
  }
  /**
   * 列挙型のファイルを開き、値をバリアントの名前の文字列で返す。
   * @param {string} url
   * @param {string[]} variants
   * @returns {Promise<HttpSpatialIdMap>}
   */
  static openEnum(url, variants) {
    let ptr0, len0, ptr1, len1;
    try {
      ptr0 = passStringToWasm0(url, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
      len0 = WASM_VECTOR_LEN;
      ptr1 = passArrayJsValueToWasm0(variants, wasm.__wbindgen_malloc);
      len1 = WASM_VECTOR_LEN;
    } catch (e) {
      if (ptr1) {
        wasm.__externref_drop_slice(ptr1, len1);
        wasm.__wbindgen_free(ptr1, len1 * 4, 4);
      }
      if (ptr0) {
        wasm.__wbindgen_free(ptr0, len0 * 1, 1);
      }
      throw e;
    }
    const ret = wasm.httpspatialidmap_openEnum(ptr0, len0, ptr1, len1);
    return ret;
  }
  /**
   * `valueType` はファイルに記録した値の型名（`empty`、`uint8`〜`uint64`、`int8`〜`int64`、`boolean`、`string`）。
   * @param {string} url
   * @param {string} value_type
   * @returns {Promise<HttpSpatialIdMap>}
   */
  static open(url, value_type) {
    let ptr0, len0, ptr1, len1;
    try {
      ptr0 = passStringToWasm0(url, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
      len0 = WASM_VECTOR_LEN;
      ptr1 = passStringToWasm0(value_type, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
      len1 = WASM_VECTOR_LEN;
    } catch (e) {
      if (ptr1) {
        wasm.__wbindgen_free(ptr1, len1 * 1, 1);
      }
      if (ptr0) {
        wasm.__wbindgen_free(ptr0, len0 * 1, 1);
      }
      throw e;
    }
    const ret = wasm.httpspatialidmap_open(ptr0, len0, ptr1, len1);
    return ret;
  }
  /**
   * @param {Float64Array | number[]} allowed_intervals
   * @returns {HttpIter}
   */
  timeInterval(allowed_intervals) {
    const ptr0 = passArrayF64ToWasm0(allowed_intervals, wasm.__wbindgen_malloc);
    const len0 = WASM_VECTOR_LEN;
    const ret = wasm.httpspatialidmap_timeInterval(this.__wbg_ptr, ptr0, len0);
    if (ret[2]) {
      throw takeFromExternrefTable0(ret[1]);
    }
    return HttpIter.__wrap(ret[0]);
  }
  /**
   * ファイルに記録されている値の型だけを読む。列挙型はバリアントの名前の配列、それ以外は型名の文字列を返す。
   * @param {string} url
   * @returns {Promise<any>}
   */
  static valueType(url) {
    const ptr0 = passStringToWasm0(url, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len0 = WASM_VECTOR_LEN;
    const ret = wasm.httpspatialidmap_valueType(ptr0, len0);
    return ret;
  }
};
if (Symbol.dispose) HttpSpatialIdMap.prototype[Symbol.dispose] = HttpSpatialIdMap.prototype.free;
var Query = class {
  __destroy_into_raw() {
    const ptr = this.__wbg_ptr;
    this.__wbg_ptr = 0;
    QueryFinalization.unregister(this);
    return ptr;
  }
  free() {
    const ptr = this.__destroy_into_raw();
    wasm.__wbg_query_free(ptr, 0);
  }
  /**
   * @param {string} name
   * @param {HttpSpatialIdMap} map
   */
  bindHttpMap(name, map) {
    _assertClass(map, HttpSpatialIdMap);
    const ptr0 = passStringToWasm0(name, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len0 = WASM_VECTOR_LEN;
    wasm.query_bindHttpMap(this.__wbg_ptr, ptr0, len0, map.__wbg_ptr);
  }
  /**
   * @param {string} name
   * @param {SpatialIdMap} map
   */
  bindMap(name, map) {
    _assertClass(map, SpatialIdMap);
    const ptr0 = passStringToWasm0(name, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len0 = WASM_VECTOR_LEN;
    wasm.query_bindMap(this.__wbg_ptr, ptr0, len0, map.__wbg_ptr);
  }
  /**
   * [`get`](Self::get) と同じだが、どちらの読み方の Query も評価できる。
   *
   * 非同期の評価は RangeId で返すので、同じ領域を表す FlexId に直して返す。
   * `signal` が中断されると、`signal.reason` で reject する。
   * @param {Float64Array | number[] | null | undefined} targets
   * @param {boolean} overlapping
   * @param {AbortSignal | null} [signal]
   * @returns {[Float64Array, unknown[]]}
   */
  getAsync(targets, overlapping, signal) {
    const val2 = +overlapping;
    let ptr, ptr0, len0;
    try {
      ptr = this.__destroy_into_raw();
      ptr0 = isLikeNone(targets) ? 0 : passArrayF64ToWasm0(targets, wasm.__wbindgen_malloc);
      len0 = WASM_VECTOR_LEN;
    } catch (e) {
      if (ptr0) {
        wasm.__wbindgen_free(ptr0, len0 * 8, 8);
      }
      if (ptr) wasm.__wbg_query_free(ptr, 1);
      throw e;
    }
    const ret = wasm.query_getAsync(ptr, ptr0, len0, val2, isLikeNone(signal) ? 0 : addToExternrefTable0(signal));
    return ret;
  }
  /**
   * `targets` の中にある部分を `[FlexId の数値列, 値の配列]` で返す。`targets` を省くと全体を返す。
   *
   * `overlapping` のとき `targets` で切り取らない。
   * @param {Float64Array | number[] | null | undefined} targets
   * @param {boolean} overlapping
   * @returns {[Float64Array, unknown[]]}
   */
  get(targets, overlapping) {
    const val2 = +overlapping;
    let ptr, ptr0, len0;
    try {
      ptr = this.__destroy_into_raw();
      ptr0 = isLikeNone(targets) ? 0 : passArrayF64ToWasm0(targets, wasm.__wbindgen_malloc);
      len0 = WASM_VECTOR_LEN;
    } catch (e) {
      if (ptr0) {
        wasm.__wbindgen_free(ptr0, len0 * 8, 8);
      }
      if (ptr) wasm.__wbg_query_free(ptr, 1);
      throw e;
    }
    const ret = wasm.query_get(ptr, ptr0, len0, val2);
    if (ret[2]) {
      throw takeFromExternrefTable0(ret[1]);
    }
    return takeFromExternrefTable0(ret[0]);
  }
  /**
   * @param {string} plan_json
   */
  constructor(plan_json) {
    const ptr0 = passStringToWasm0(plan_json, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len0 = WASM_VECTOR_LEN;
    const ret = wasm.query_new(ptr0, len0);
    if (ret[2]) {
      throw takeFromExternrefTable0(ret[1]);
    }
    this.__wbg_ptr = ret[0];
    QueryFinalization.register(this, this.__wbg_ptr, this);
    return this;
  }
  /**
   * @param {AbortSignal | null} [signal]
   * @returns {Promise<SpatialIdMap>}
   */
  toMapAsync(signal) {
    const ptr = this.__destroy_into_raw();
    const ret = wasm.query_toMapAsync(ptr, isLikeNone(signal) ? 0 : addToExternrefTable0(signal));
    return ret;
  }
  /**
   * @returns {SpatialIdMap}
   */
  toMap() {
    const ptr = this.__destroy_into_raw();
    const ret = wasm.query_toMap(ptr);
    if (ret[2]) {
      throw takeFromExternrefTable0(ret[1]);
    }
    return SpatialIdMap.__wrap(ret[0]);
  }
  /**
   * @param {AbortSignal | null} [signal]
   * @returns {Promise<SpatialIdSet>}
   */
  toSetAsync(signal) {
    const ptr = this.__destroy_into_raw();
    const ret = wasm.query_toSetAsync(ptr, isLikeNone(signal) ? 0 : addToExternrefTable0(signal));
    return ret;
  }
  /**
   * @returns {SpatialIdSet}
   */
  toSet() {
    const ptr = this.__destroy_into_raw();
    const ret = wasm.query_toSet(ptr);
    if (ret[2]) {
      throw takeFromExternrefTable0(ret[1]);
    }
    return SpatialIdSet.__wrap(ret[0]);
  }
  validate() {
    const ptr = this.__destroy_into_raw();
    const ret = wasm.query_validate(ptr);
    if (ret[1]) {
      throw takeFromExternrefTable0(ret[0]);
    }
  }
};
if (Symbol.dispose) Query.prototype[Symbol.dispose] = Query.prototype.free;
var SpatialIdMap = class _SpatialIdMap {
  static __wrap(ptr) {
    const obj = Object.create(_SpatialIdMap.prototype);
    obj.__wbg_ptr = ptr;
    SpatialIdMapFinalization.register(obj, obj.__wbg_ptr, obj);
    return obj;
  }
  __destroy_into_raw() {
    const ptr = this.__wbg_ptr;
    this.__wbg_ptr = 0;
    SpatialIdMapFinalization.unregister(this);
    return ptr;
  }
  free() {
    const ptr = this.__destroy_into_raw();
    wasm.__wbg_spatialidmap_free(ptr, 0);
  }
  clear() {
    wasm.spatialidmap_clear(this.__wbg_ptr);
  }
  /**
   * @returns {number}
   */
  count() {
    const ret = wasm.spatialidmap_count(this.__wbg_ptr);
    return ret >>> 0;
  }
  /**
   * @returns {[Float64Array, unknown[]]}
   */
  entries() {
    const ret = wasm.spatialidmap_entries(this.__wbg_ptr);
    return ret;
  }
  /**
   * @param {SpatialIdSet} set
   * @returns {SpatialIdMap}
   */
  static fromSet(set) {
    _assertClass(set, SpatialIdSet);
    const ret = wasm.spatialidmap_fromSet(set.__wbg_ptr);
    return _SpatialIdMap.__wrap(ret);
  }
  /**
   * @param {Float64Array | number[]} id
   * @returns {[Float64Array, unknown[]]}
   */
  getOverlapping(id) {
    const ptr0 = passArrayF64ToWasm0(id, wasm.__wbindgen_malloc);
    const len0 = WASM_VECTOR_LEN;
    const ret = wasm.spatialidmap_getOverlapping(this.__wbg_ptr, ptr0, len0);
    if (ret[2]) {
      throw takeFromExternrefTable0(ret[1]);
    }
    return takeFromExternrefTable0(ret[0]);
  }
  /**
   * 取得系は `[FlexId の数値列, 値の配列]` を返す。`RangeId` と `SingleId` への変換は TS 側で行う。
   * @param {Float64Array | number[]} id
   * @returns {[Float64Array, unknown[]]}
   */
  get(id) {
    const ptr0 = passArrayF64ToWasm0(id, wasm.__wbindgen_malloc);
    const len0 = WASM_VECTOR_LEN;
    const ret = wasm.spatialidmap_get(this.__wbg_ptr, ptr0, len0);
    if (ret[2]) {
      throw takeFromExternrefTable0(ret[1]);
    }
    return takeFromExternrefTable0(ret[0]);
  }
  /**
   * @param {Float64Array | number[]} id
   * @param {unknown} value
   */
  insert(id, value) {
    const ptr0 = passArrayF64ToWasm0(id, wasm.__wbindgen_malloc);
    const len0 = WASM_VECTOR_LEN;
    const ret = wasm.spatialidmap_insert(this.__wbg_ptr, ptr0, len0, value);
    if (ret[1]) {
      throw takeFromExternrefTable0(ret[0]);
    }
  }
  /**
   * @returns {boolean}
   */
  isEmpty() {
    const ret = wasm.spatialidmap_isEmpty(this.__wbg_ptr);
    return ret !== 0;
  }
  constructor() {
    const ret = wasm.spatialidmap_new();
    this.__wbg_ptr = ret;
    SpatialIdMapFinalization.register(this, this.__wbg_ptr, this);
    return this;
  }
  /**
   * @param {Float64Array | number[]} id
   * @returns {[Float64Array, unknown[]]}
   */
  removeOverlapping(id) {
    const ptr0 = passArrayF64ToWasm0(id, wasm.__wbindgen_malloc);
    const len0 = WASM_VECTOR_LEN;
    const ret = wasm.spatialidmap_removeOverlapping(this.__wbg_ptr, ptr0, len0);
    if (ret[2]) {
      throw takeFromExternrefTable0(ret[1]);
    }
    return takeFromExternrefTable0(ret[0]);
  }
  /**
   * @param {Float64Array | number[]} id
   * @returns {[Float64Array, unknown[]]}
   */
  remove(id) {
    const ptr0 = passArrayF64ToWasm0(id, wasm.__wbindgen_malloc);
    const len0 = WASM_VECTOR_LEN;
    const ret = wasm.spatialidmap_remove(this.__wbg_ptr, ptr0, len0);
    if (ret[2]) {
      throw takeFromExternrefTable0(ret[1]);
    }
    return takeFromExternrefTable0(ret[0]);
  }
  /**
   * @param {Float64Array | number[]} id
   * @returns {[Float64Array, unknown[]]}
   */
  spatialFaceNeighbors(id) {
    const ptr0 = passArrayF64ToWasm0(id, wasm.__wbindgen_malloc);
    const len0 = WASM_VECTOR_LEN;
    const ret = wasm.spatialidmap_spatialFaceNeighbors(this.__wbg_ptr, ptr0, len0);
    if (ret[2]) {
      throw takeFromExternrefTable0(ret[1]);
    }
    return takeFromExternrefTable0(ret[0]);
  }
  /**
   * @param {Float64Array | number[]} allowed_intervals
   * @returns {[Float64Array, unknown[]]}
   */
  timeInterval(allowed_intervals) {
    const ptr0 = passArrayF64ToWasm0(allowed_intervals, wasm.__wbindgen_malloc);
    const len0 = WASM_VECTOR_LEN;
    const ret = wasm.spatialidmap_timeInterval(this.__wbg_ptr, ptr0, len0);
    if (ret[2]) {
      throw takeFromExternrefTable0(ret[1]);
    }
    return takeFromExternrefTable0(ret[0]);
  }
};
if (Symbol.dispose) SpatialIdMap.prototype[Symbol.dispose] = SpatialIdMap.prototype.free;
var SpatialIdSet = class _SpatialIdSet {
  static __wrap(ptr) {
    const obj = Object.create(_SpatialIdSet.prototype);
    obj.__wbg_ptr = ptr;
    SpatialIdSetFinalization.register(obj, obj.__wbg_ptr, obj);
    return obj;
  }
  __destroy_into_raw() {
    const ptr = this.__wbg_ptr;
    this.__wbg_ptr = 0;
    SpatialIdSetFinalization.unregister(this);
    return ptr;
  }
  free() {
    const ptr = this.__destroy_into_raw();
    wasm.__wbg_spatialidset_free(ptr, 0);
  }
  clear() {
    wasm.spatialidset_clear(this.__wbg_ptr);
  }
  /**
   * @returns {number}
   */
  count() {
    const ret = wasm.spatialidset_count(this.__wbg_ptr);
    return ret >>> 0;
  }
  /**
   * @param {SpatialIdSet} other
   * @returns {SpatialIdSet}
   */
  difference(other) {
    _assertClass(other, _SpatialIdSet);
    const ret = wasm.spatialidset_difference(this.__wbg_ptr, other.__wbg_ptr);
    return _SpatialIdSet.__wrap(ret);
  }
  /**
   * @param {SpatialIdMap} map
   * @returns {SpatialIdSet}
   */
  static fromMap(map) {
    _assertClass(map, SpatialIdMap);
    const ret = wasm.spatialidset_fromMap(map.__wbg_ptr);
    return _SpatialIdSet.__wrap(ret);
  }
  /**
   * @param {Float64Array | number[]} id
   * @returns {Float64Array}
   */
  getOverlapping(id) {
    const ptr0 = passArrayF64ToWasm0(id, wasm.__wbindgen_malloc);
    const len0 = WASM_VECTOR_LEN;
    const ret = wasm.spatialidset_getOverlapping(this.__wbg_ptr, ptr0, len0);
    if (ret[3]) {
      throw takeFromExternrefTable0(ret[2]);
    }
    var v2 = getArrayF64FromWasm0(ret[0], ret[1]).slice();
    wasm.__wbindgen_free(ret[0], ret[1] * 8, 8);
    return v2;
  }
  /**
   * 取得系は FlexId の数値列を返す。`RangeId` と `SingleId` への変換は TS 側で行う。
   * @param {Float64Array | number[]} id
   * @returns {Float64Array}
   */
  get(id) {
    const ptr0 = passArrayF64ToWasm0(id, wasm.__wbindgen_malloc);
    const len0 = WASM_VECTOR_LEN;
    const ret = wasm.spatialidset_get(this.__wbg_ptr, ptr0, len0);
    if (ret[3]) {
      throw takeFromExternrefTable0(ret[2]);
    }
    var v2 = getArrayF64FromWasm0(ret[0], ret[1]).slice();
    wasm.__wbindgen_free(ret[0], ret[1] * 8, 8);
    return v2;
  }
  /**
   * @returns {Float64Array}
   */
  ids() {
    const ret = wasm.spatialidset_ids(this.__wbg_ptr);
    var v1 = getArrayF64FromWasm0(ret[0], ret[1]).slice();
    wasm.__wbindgen_free(ret[0], ret[1] * 8, 8);
    return v1;
  }
  /**
   * @param {Float64Array | number[]} id
   */
  insert(id) {
    const ptr0 = passArrayF64ToWasm0(id, wasm.__wbindgen_malloc);
    const len0 = WASM_VECTOR_LEN;
    const ret = wasm.spatialidset_insert(this.__wbg_ptr, ptr0, len0);
    if (ret[1]) {
      throw takeFromExternrefTable0(ret[0]);
    }
  }
  /**
   * @param {SpatialIdSet} other
   * @returns {SpatialIdSet}
   */
  intersection(other) {
    _assertClass(other, _SpatialIdSet);
    const ret = wasm.spatialidset_intersection(this.__wbg_ptr, other.__wbg_ptr);
    return _SpatialIdSet.__wrap(ret);
  }
  /**
   * @returns {boolean}
   */
  isEmpty() {
    const ret = wasm.spatialidset_isEmpty(this.__wbg_ptr);
    return ret !== 0;
  }
  constructor() {
    const ret = wasm.spatialidset_new();
    this.__wbg_ptr = ret;
    SpatialIdSetFinalization.register(this, this.__wbg_ptr, this);
    return this;
  }
  /**
   * @param {Float64Array | number[]} id
   * @returns {Float64Array}
   */
  removeOverlapping(id) {
    const ptr0 = passArrayF64ToWasm0(id, wasm.__wbindgen_malloc);
    const len0 = WASM_VECTOR_LEN;
    const ret = wasm.spatialidset_removeOverlapping(this.__wbg_ptr, ptr0, len0);
    if (ret[3]) {
      throw takeFromExternrefTable0(ret[2]);
    }
    var v2 = getArrayF64FromWasm0(ret[0], ret[1]).slice();
    wasm.__wbindgen_free(ret[0], ret[1] * 8, 8);
    return v2;
  }
  /**
   * @param {Float64Array | number[]} id
   * @returns {Float64Array}
   */
  remove(id) {
    const ptr0 = passArrayF64ToWasm0(id, wasm.__wbindgen_malloc);
    const len0 = WASM_VECTOR_LEN;
    const ret = wasm.spatialidset_remove(this.__wbg_ptr, ptr0, len0);
    if (ret[3]) {
      throw takeFromExternrefTable0(ret[2]);
    }
    var v2 = getArrayF64FromWasm0(ret[0], ret[1]).slice();
    wasm.__wbindgen_free(ret[0], ret[1] * 8, 8);
    return v2;
  }
  /**
   * @param {Float64Array | number[]} id
   * @returns {Float64Array}
   */
  spatialFaceNeighbors(id) {
    const ptr0 = passArrayF64ToWasm0(id, wasm.__wbindgen_malloc);
    const len0 = WASM_VECTOR_LEN;
    const ret = wasm.spatialidset_spatialFaceNeighbors(this.__wbg_ptr, ptr0, len0);
    if (ret[3]) {
      throw takeFromExternrefTable0(ret[2]);
    }
    var v2 = getArrayF64FromWasm0(ret[0], ret[1]).slice();
    wasm.__wbindgen_free(ret[0], ret[1] * 8, 8);
    return v2;
  }
  /**
   * @param {Float64Array | number[]} allowed_intervals
   * @returns {Float64Array}
   */
  timeInterval(allowed_intervals) {
    const ptr0 = passArrayF64ToWasm0(allowed_intervals, wasm.__wbindgen_malloc);
    const len0 = WASM_VECTOR_LEN;
    const ret = wasm.spatialidset_timeInterval(this.__wbg_ptr, ptr0, len0);
    if (ret[3]) {
      throw takeFromExternrefTable0(ret[2]);
    }
    var v2 = getArrayF64FromWasm0(ret[0], ret[1]).slice();
    wasm.__wbindgen_free(ret[0], ret[1] * 8, 8);
    return v2;
  }
  /**
   * @param {SpatialIdSet} other
   * @returns {SpatialIdSet}
   */
  union(other) {
    _assertClass(other, _SpatialIdSet);
    const ret = wasm.spatialidset_union(this.__wbg_ptr, other.__wbg_ptr);
    return _SpatialIdSet.__wrap(ret);
  }
};
if (Symbol.dispose) SpatialIdSet.prototype[Symbol.dispose] = SpatialIdSet.prototype.free;
function geometryCylinderCoverRangeIds(coords, radius_m, z) {
  const val2 = +radius_m;
  const val3 = +z;
  const ptr0 = passArrayF64ToWasm0(coords, wasm.__wbindgen_malloc);
  const len0 = WASM_VECTOR_LEN;
  const ret = wasm.geometryCylinderCoverRangeIds(ptr0, len0, val2, val3);
  if (ret[3]) {
    throw takeFromExternrefTable0(ret[2]);
  }
  var v4 = getArrayF64FromWasm0(ret[0], ret[1]).slice();
  wasm.__wbindgen_free(ret[0], ret[1] * 8, 8);
  return v4;
}
function geometryCylinderCoverSingleIds(coords, radius_m, z) {
  const val2 = +radius_m;
  const val3 = +z;
  const ptr0 = passArrayF64ToWasm0(coords, wasm.__wbindgen_malloc);
  const len0 = WASM_VECTOR_LEN;
  const ret = wasm.geometryCylinderCoverSingleIds(ptr0, len0, val2, val3);
  if (ret[3]) {
    throw takeFromExternrefTable0(ret[2]);
  }
  var v4 = getArrayF64FromWasm0(ret[0], ret[1]).slice();
  wasm.__wbindgen_free(ret[0], ret[1] * 8, 8);
  return v4;
}
function geometryCylinderRoughSurfacesWithZ(coords, radius_m, z) {
  const val2 = +radius_m;
  const val3 = +z;
  const ptr0 = passArrayF64ToWasm0(coords, wasm.__wbindgen_malloc);
  const len0 = WASM_VECTOR_LEN;
  const ret = wasm.geometryCylinderRoughSurfacesWithZ(ptr0, len0, val2, val3);
  if (ret[2]) {
    throw takeFromExternrefTable0(ret[1]);
  }
  return takeFromExternrefTable0(ret[0]);
}
function geometryLineCoverSingleIds(coords, z) {
  const val2 = +z;
  const ptr0 = passArrayF64ToWasm0(coords, wasm.__wbindgen_malloc);
  const len0 = WASM_VECTOR_LEN;
  const ret = wasm.geometryLineCoverSingleIds(ptr0, len0, val2);
  if (ret[3]) {
    throw takeFromExternrefTable0(ret[2]);
  }
  var v3 = getArrayF64FromWasm0(ret[0], ret[1]).slice();
  wasm.__wbindgen_free(ret[0], ret[1] * 8, 8);
  return v3;
}
function geometryPolygonCoverSingleIds(coords, z) {
  const val2 = +z;
  const ptr0 = passArrayF64ToWasm0(coords, wasm.__wbindgen_malloc);
  const len0 = WASM_VECTOR_LEN;
  const ret = wasm.geometryPolygonCoverSingleIds(ptr0, len0, val2);
  if (ret[3]) {
    throw takeFromExternrefTable0(ret[2]);
  }
  var v3 = getArrayF64FromWasm0(ret[0], ret[1]).slice();
  wasm.__wbindgen_free(ret[0], ret[1] * 8, 8);
  return v3;
}
function geometryPolygonCreate(coords, epsilon_m) {
  const val2 = +epsilon_m;
  const ptr0 = passArrayF64ToWasm0(coords, wasm.__wbindgen_malloc);
  const len0 = WASM_VECTOR_LEN;
  const ret = wasm.geometryPolygonCreate(ptr0, len0, val2);
  if (ret[3]) {
    throw takeFromExternrefTable0(ret[2]);
  }
  var v3 = getArrayF64FromWasm0(ret[0], ret[1]).slice();
  wasm.__wbindgen_free(ret[0], ret[1] * 8, 8);
  return v3;
}
function geometryPolygonExpandTriangles(coords) {
  const ptr0 = passArrayF64ToWasm0(coords, wasm.__wbindgen_malloc);
  const len0 = WASM_VECTOR_LEN;
  const ret = wasm.geometryPolygonExpandTriangles(ptr0, len0);
  if (ret[3]) {
    throw takeFromExternrefTable0(ret[2]);
  }
  var v2 = getArrayF64FromWasm0(ret[0], ret[1]).slice();
  wasm.__wbindgen_free(ret[0], ret[1] * 8, 8);
  return v2;
}
function geometrySolidCoverRangeIds(coords, ring_lens, epsilon_m, z) {
  const val3 = +epsilon_m;
  const val4 = +z;
  let ptr0, len0, ptr1, len1;
  try {
    ptr0 = passArrayF64ToWasm0(coords, wasm.__wbindgen_malloc);
    len0 = WASM_VECTOR_LEN;
    ptr1 = passArray32ToWasm0(ring_lens, wasm.__wbindgen_malloc);
    len1 = WASM_VECTOR_LEN;
  } catch (e) {
    if (ptr1) {
      wasm.__wbindgen_free(ptr1, len1 * 4, 4);
    }
    if (ptr0) {
      wasm.__wbindgen_free(ptr0, len0 * 8, 8);
    }
    throw e;
  }
  const ret = wasm.geometrySolidCoverRangeIds(ptr0, len0, ptr1, len1, val3, val4);
  if (ret[3]) {
    throw takeFromExternrefTable0(ret[2]);
  }
  var v5 = getArrayF64FromWasm0(ret[0], ret[1]).slice();
  wasm.__wbindgen_free(ret[0], ret[1] * 8, 8);
  return v5;
}
function geometrySolidCoverSingleIds(coords, ring_lens, epsilon_m, z) {
  const val3 = +epsilon_m;
  const val4 = +z;
  let ptr0, len0, ptr1, len1;
  try {
    ptr0 = passArrayF64ToWasm0(coords, wasm.__wbindgen_malloc);
    len0 = WASM_VECTOR_LEN;
    ptr1 = passArray32ToWasm0(ring_lens, wasm.__wbindgen_malloc);
    len1 = WASM_VECTOR_LEN;
  } catch (e) {
    if (ptr1) {
      wasm.__wbindgen_free(ptr1, len1 * 4, 4);
    }
    if (ptr0) {
      wasm.__wbindgen_free(ptr0, len0 * 8, 8);
    }
    throw e;
  }
  const ret = wasm.geometrySolidCoverSingleIds(ptr0, len0, ptr1, len1, val3, val4);
  if (ret[3]) {
    throw takeFromExternrefTable0(ret[2]);
  }
  var v5 = getArrayF64FromWasm0(ret[0], ret[1]).slice();
  wasm.__wbindgen_free(ret[0], ret[1] * 8, 8);
  return v5;
}
function geometrySolidValidate(coords, ring_lens, epsilon_m) {
  const val3 = +epsilon_m;
  let ptr0, len0, ptr1, len1;
  try {
    ptr0 = passArrayF64ToWasm0(coords, wasm.__wbindgen_malloc);
    len0 = WASM_VECTOR_LEN;
    ptr1 = passArray32ToWasm0(ring_lens, wasm.__wbindgen_malloc);
    len1 = WASM_VECTOR_LEN;
  } catch (e) {
    if (ptr1) {
      wasm.__wbindgen_free(ptr1, len1 * 4, 4);
    }
    if (ptr0) {
      wasm.__wbindgen_free(ptr0, len0 * 8, 8);
    }
    throw e;
  }
  const ret = wasm.geometrySolidValidate(ptr0, len0, ptr1, len1, val3);
  if (ret[1]) {
    throw takeFromExternrefTable0(ret[0]);
  }
}
function geometrySphereCoverSingleIds(lat, lon, alt, radius_m, z) {
  const ret = wasm.geometrySphereCoverSingleIds(lat, lon, alt, radius_m, z);
  if (ret[3]) {
    throw takeFromExternrefTable0(ret[2]);
  }
  var v1 = getArrayF64FromWasm0(ret[0], ret[1]).slice();
  wasm.__wbindgen_free(ret[0], ret[1] * 8, 8);
  return v1;
}
function geometryTriangleArea(coords) {
  const ptr0 = passArrayF64ToWasm0(coords, wasm.__wbindgen_malloc);
  const len0 = WASM_VECTOR_LEN;
  const ret = wasm.geometryTriangleArea(ptr0, len0);
  if (ret[2]) {
    throw takeFromExternrefTable0(ret[1]);
  }
  return ret[0];
}
function geometryTriangleCoverSingleIds(coords, z) {
  const val2 = +z;
  const ptr0 = passArrayF64ToWasm0(coords, wasm.__wbindgen_malloc);
  const len0 = WASM_VECTOR_LEN;
  const ret = wasm.geometryTriangleCoverSingleIds(ptr0, len0, val2);
  if (ret[3]) {
    throw takeFromExternrefTable0(ret[2]);
  }
  var v3 = getArrayF64FromWasm0(ret[0], ret[1]).slice();
  wasm.__wbindgen_free(ret[0], ret[1] * 8, 8);
  return v3;
}
function geometryTubeCoverSingleIds(coords, radius_m, z) {
  const val2 = +radius_m;
  const val3 = +z;
  const ptr0 = passArrayF64ToWasm0(coords, wasm.__wbindgen_malloc);
  const len0 = WASM_VECTOR_LEN;
  const ret = wasm.geometryTubeCoverSingleIds(ptr0, len0, val2, val3);
  if (ret[3]) {
    throw takeFromExternrefTable0(ret[2]);
  }
  var v4 = getArrayF64FromWasm0(ret[0], ret[1]).slice();
  wasm.__wbindgen_free(ret[0], ret[1] * 8, 8);
  return v4;
}
function initThreadPool(num_threads) {
  const ret = wasm.initThreadPool(num_threads);
  return ret;
}
function start() {
  wasm.start();
}
var wbg_rayon_PoolBuilder = class _wbg_rayon_PoolBuilder {
  static __wrap(ptr) {
    const obj = Object.create(_wbg_rayon_PoolBuilder.prototype);
    obj.__wbg_ptr = ptr;
    wbg_rayon_PoolBuilderFinalization.register(obj, obj.__wbg_ptr, obj);
    return obj;
  }
  __destroy_into_raw() {
    const ptr = this.__wbg_ptr;
    this.__wbg_ptr = 0;
    wbg_rayon_PoolBuilderFinalization.unregister(this);
    return ptr;
  }
  free() {
    const ptr = this.__destroy_into_raw();
    wasm.__wbg_wbg_rayon_poolbuilder_free(ptr, 0);
  }
  build() {
    wasm.wbg_rayon_poolbuilder_build(this.__wbg_ptr);
  }
  /**
   * @returns {number}
   */
  numThreads() {
    const ret = wasm.wbg_rayon_poolbuilder_numThreads(this.__wbg_ptr);
    return ret >>> 0;
  }
  /**
   * @returns {number}
   */
  receiver() {
    const ret = wasm.wbg_rayon_poolbuilder_receiver(this.__wbg_ptr);
    return ret >>> 0;
  }
};
if (Symbol.dispose) wbg_rayon_PoolBuilder.prototype[Symbol.dispose] = wbg_rayon_PoolBuilder.prototype.free;
function wbg_rayon_start_worker(receiver) {
  wasm.wbg_rayon_start_worker(receiver);
}
function __wbg_get_imports(memory) {
  const import0 = {
    __proto__: null,
    __wbg_Error_208446807d0d1e30: function(arg0, arg1) {
      const ret = Error(getStringFromWasm0(arg0, arg1));
      return ret;
    },
    __wbg___wbindgen_boolean_get_4f1baf9a00be3c74: function(arg0) {
      const v = arg0;
      const ret = typeof v === "boolean" ? v : void 0;
      return isLikeNone(ret) ? 16777215 : ret ? 1 : 0;
    },
    __wbg___wbindgen_debug_string_f249a2a76caa9a55: function(arg0, arg1) {
      const ret = debugString(arg1);
      const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
      const len1 = WASM_VECTOR_LEN;
      getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 1, len1, true);
      getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, ptr1, true);
    },
    __wbg___wbindgen_is_function_741ff2bb612836f5: function(arg0) {
      const ret = typeof arg0 === "function";
      return ret;
    },
    __wbg___wbindgen_is_undefined_be5b34249ff1fc15: function(arg0) {
      const ret = arg0 === void 0;
      return ret;
    },
    __wbg___wbindgen_memory_17a1178bc3328ea3: function() {
      const ret = wasm.memory;
      return ret;
    },
    __wbg___wbindgen_module_2e98e71e8e96b4ac: function() {
      const ret = wasmModule;
      return ret;
    },
    __wbg___wbindgen_number_get_934b640d0889af78: function(arg0, arg1) {
      const obj = arg1;
      const ret = typeof obj === "number" ? obj : void 0;
      getDataViewMemory0().setFloat64((arg0 >>> 0) + 8 * 1, isLikeNone(ret) ? 0 : ret, true);
      getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, !isLikeNone(ret), true);
    },
    __wbg___wbindgen_rethrow_d953c34c2e20677f: function(arg0) {
      throw arg0;
    },
    __wbg___wbindgen_string_get_7ce8eee7fd327545: function(arg0, arg1) {
      const obj = arg1;
      const ret = typeof obj === "string" ? obj : void 0;
      var ptr1 = isLikeNone(ret) ? 0 : passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
      var len1 = WASM_VECTOR_LEN;
      getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 1, len1, true);
      getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, ptr1, true);
    },
    __wbg___wbindgen_throw_4c88d8bf264fd984: function(arg0, arg1) {
      throw new Error(getStringFromWasm0(arg0, arg1));
    },
    __wbg__wbg_cb_unref_09736879a3f67559: function(arg0) {
      arg0._wbg_cb_unref();
    },
    __wbg_abort_d3b62653236ec492: function(arg0, arg1) {
      arg0.abort(arg1);
    },
    __wbg_abort_f8d1589eb0c65ee2: function(arg0) {
      arg0.abort();
    },
    __wbg_aborted_31456edf1be00084: function(arg0) {
      const ret = arg0.aborted;
      return ret;
    },
    __wbg_addEventListener_847fd86b8c33ec43: function() {
      return handleError(function(arg0, arg1, arg2, arg3) {
        arg0.addEventListener(getStringFromWasm0(arg1, arg2), arg3);
      }, arguments);
    },
    __wbg_append_ba9a4dc30a0323fd: function() {
      return handleError(function(arg0, arg1, arg2, arg3, arg4) {
        arg0.append(getStringFromWasm0(arg1, arg2), getStringFromWasm0(arg3, arg4));
      }, arguments);
    },
    __wbg_arrayBuffer_2c99a9ba14ba536c: function() {
      return handleError(function(arg0) {
        const ret = arg0.arrayBuffer();
        return ret;
      }, arguments);
    },
    __wbg_async_d07a488424b248e8: function(arg0) {
      const ret = arg0.async;
      return ret;
    },
    __wbg_buffer_0eaa216bac6b8749: function(arg0) {
      const ret = arg0.buffer;
      return ret;
    },
    __wbg_call_a410eb4b59ed5965: function() {
      return handleError(function(arg0, arg1, arg2) {
        const ret = arg0.call(arg1, arg2);
        return ret;
      }, arguments);
    },
    __wbg_clearTimeout_1daad5c6ee4fcd3b: function(arg0) {
      const ret = clearTimeout(arg0);
      return ret;
    },
    __wbg_data_6d94f1893c1a6f56: function(arg0) {
      const ret = arg0.data;
      return ret;
    },
    __wbg_done_57e08d0be6e30c02: function(arg0) {
      const ret = arg0.done;
      return ret;
    },
    __wbg_entries_fb0b3ba27a6e0bf7: function(arg0) {
      const ret = arg0.entries();
      return ret;
    },
    __wbg_error_757e9472f8410341: function(arg0, arg1) {
      let deferred0_0;
      let deferred0_1;
      try {
        deferred0_0 = arg0;
        deferred0_1 = arg1;
        console.error(getStringFromWasm0(arg0, arg1));
      } finally {
        wasm.__wbindgen_free(deferred0_0, deferred0_1, 1);
      }
    },
    __wbg_fetch_41d29a2b2428e0c7: function(arg0, arg1) {
      const ret = arg0.fetch(arg1);
      return ret;
    },
    __wbg_fetch_7a37768ab67c5bd8: function(arg0) {
      const ret = fetch(arg0);
      return ret;
    },
    __wbg_get_d7176cfb76d71114: function(arg0, arg1) {
      const ret = arg0[arg1 >>> 0];
      return ret;
    },
    __wbg_has_2c4d5cf25ec8c1cf: function() {
      return handleError(function(arg0, arg1) {
        const ret = Reflect.has(arg0, arg1);
        return ret;
      }, arguments);
    },
    __wbg_headers_5fc0106c076eb731: function(arg0) {
      const ret = arg0.headers;
      return ret;
    },
    __wbg_httpspatialidmap_new: function(arg0) {
      const ret = HttpSpatialIdMap.__wrap(arg0);
      return ret;
    },
    __wbg_instanceof_Response_5b0b4f7f1daeae51: function(arg0) {
      let result;
      try {
        result = arg0 instanceof Response;
      } catch (_) {
        result = false;
      }
      const ret = result;
      return ret;
    },
    __wbg_instanceof_Window_5cf453f5639aa1a2: function(arg0) {
      let result;
      try {
        result = arg0 instanceof Window;
      } catch (_) {
        result = false;
      }
      const ret = result;
      return ret;
    },
    __wbg_isArray_bcf1376d0d732d08: function(arg0) {
      const ret = Array.isArray(arg0);
      return ret;
    },
    __wbg_length_186163212ffe79c3: function(arg0) {
      const ret = arg0.length;
      return ret;
    },
    __wbg_new_13de428334042d26: function(arg0) {
      const ret = new Uint8Array(arg0);
      return ret;
    },
    __wbg_new_277c27c26f94cbc2: function() {
      return handleError(function() {
        const ret = new Headers();
        return ret;
      }, arguments);
    },
    __wbg_new_37eb45aaf5eeb820: function() {
      const ret = new Array();
      return ret;
    },
    __wbg_new_4416a2fe2fac9c65: function(arg0, arg1) {
      const ret = new TypeError(getStringFromWasm0(arg0, arg1));
      return ret;
    },
    __wbg_new_5f28518387ad0e34: function() {
      return handleError(function() {
        const ret = new AbortController();
        return ret;
      }, arguments);
    },
    __wbg_new_68957d2a912dfa0a: function(arg0) {
      const ret = new Int32Array(arg0);
      return ret;
    },
    __wbg_new_8a1847cd91d0d7fb: function(arg0, arg1) {
      const ret = new RangeError(getStringFromWasm0(arg0, arg1));
      return ret;
    },
    __wbg_new_ba40181b3f24ac80: function(arg0, arg1) {
      try {
        var state0 = { a: arg0, b: arg1 };
        var cb0 = (arg02, arg12) => {
          const a = state0.a;
          state0.a = 0;
          try {
            return wasm_bindgen_fd573291e4ab663d___convert__closures_____invoke___js_sys_66568a43d4c6a7eb___Function_fn_wasm_bindgen_fd573291e4ab663d___JsValue_____wasm_bindgen_fd573291e4ab663d___sys__Undefined___js_sys_66568a43d4c6a7eb___Function_fn_wasm_bindgen_fd573291e4ab663d___JsValue_____wasm_bindgen_fd573291e4ab663d___sys__Undefined_______true_(a, state0.b, arg02, arg12);
          } finally {
            state0.a = a;
          }
        };
        const ret = new Promise(cb0);
        return ret;
      } finally {
        state0.a = 0;
      }
    },
    __wbg_new_bb74001155cb8ca8: function() {
      const ret = new Error();
      return ret;
    },
    __wbg_new_cd4348290afae586: function() {
      const ret = new Object();
      return ret;
    },
    __wbg_new_from_slice_3512352010266e02: function(arg0, arg1) {
      const ret = new Uint32Array(getArrayU32FromWasm0(arg0, arg1));
      return ret;
    },
    __wbg_new_from_slice_aaf85a9746711968: function(arg0, arg1) {
      const ret = new Float64Array(getArrayF64FromWasm0(arg0, arg1));
      return ret;
    },
    __wbg_new_from_slice_b8daf545a41c6aa0: function(arg0, arg1) {
      const ret = new Uint8Array(getArrayU8FromWasm0(arg0, arg1));
      return ret;
    },
    __wbg_new_typed_e09da9dae6ee5935: function(arg0, arg1) {
      try {
        var state0 = { a: arg0, b: arg1 };
        var cb0 = (arg02, arg12) => {
          const a = state0.a;
          state0.a = 0;
          try {
            return wasm_bindgen_fd573291e4ab663d___convert__closures_____invoke___js_sys_66568a43d4c6a7eb___Function_fn_wasm_bindgen_fd573291e4ab663d___JsValue_____wasm_bindgen_fd573291e4ab663d___sys__Undefined___js_sys_66568a43d4c6a7eb___Function_fn_wasm_bindgen_fd573291e4ab663d___JsValue_____wasm_bindgen_fd573291e4ab663d___sys__Undefined_______true_(a, state0.b, arg02, arg12);
          } finally {
            state0.a = a;
          }
        };
        const ret = new Promise(cb0);
        return ret;
      } finally {
        state0.a = 0;
      }
    },
    __wbg_new_with_str_and_init_d9f6b5611184e16b: function() {
      return handleError(function(arg0, arg1, arg2) {
        const ret = new Request(getStringFromWasm0(arg0, arg1), arg2);
        return ret;
      }, arguments);
    },
    __wbg_new_worker_ab40b804322ae831: function(arg0, arg1) {
      const ret = new Worker(getStringFromWasm0(arg0, arg1));
      return ret;
    },
    __wbg_next_af5ac6a08bb0a717: function() {
      return handleError(function(arg0) {
        const ret = arg0.next();
        return ret;
      }, arguments);
    },
    __wbg_of_4cc373bef1f715a4: function(arg0, arg1, arg2) {
      const ret = Array.of(arg0, arg1, arg2);
      return ret;
    },
    __wbg_of_e7ea0fcd535c1444: function(arg0, arg1) {
      const ret = Array.of(arg0, arg1);
      return ret;
    },
    __wbg_postMessage_a8a190b3536a4954: function() {
      return handleError(function(arg0, arg1) {
        arg0.postMessage(arg1);
      }, arguments);
    },
    __wbg_prototypesetcall_13162965d1fe7aa3: function(arg0, arg1, arg2) {
      Uint8Array.prototype.set.call(getArrayU8FromWasm0(arg0, arg1), arg2);
    },
    __wbg_push_c9f4893fc209f768: function(arg0, arg1) {
      const ret = arg0.push(arg1);
      return ret;
    },
    __wbg_queueMicrotask_1e8503a8a690f0a3: function(arg0) {
      const ret = arg0.queueMicrotask;
      return ret;
    },
    __wbg_queueMicrotask_4a1a4d8dd332373b: function(arg0) {
      queueMicrotask(arg0);
    },
    __wbg_reason_ebc3432467af6eae: function(arg0) {
      const ret = arg0.reason;
      return ret;
    },
    __wbg_removeEventListener_4e20bd5fac3de092: function() {
      return handleError(function(arg0, arg1, arg2, arg3) {
        arg0.removeEventListener(getStringFromWasm0(arg1, arg2), arg3);
      }, arguments);
    },
    __wbg_resolve_dbf78ab4942478b0: function(arg0) {
      const ret = Promise.resolve(arg0);
      return ret;
    },
    __wbg_setTimeout_b4a9096784635514: function(arg0, arg1) {
      const ret = setTimeout(arg0, arg1);
      return ret;
    },
    __wbg_set_2793479888329cb6: function() {
      return handleError(function(arg0, arg1, arg2) {
        const ret = Reflect.set(arg0, arg1, arg2);
        return ret;
      }, arguments);
    },
    __wbg_set_body_877d5251e78ca815: function(arg0, arg1) {
      arg0.body = arg1;
    },
    __wbg_set_cache_7a23201e29cbd632: function(arg0, arg1) {
      arg0.cache = __wbindgen_enum_RequestCache[arg1];
    },
    __wbg_set_credentials_bb5277b4006149d4: function(arg0, arg1) {
      arg0.credentials = __wbindgen_enum_RequestCredentials[arg1];
    },
    __wbg_set_headers_6d75a7df4eb22716: function(arg0, arg1) {
      arg0.headers = arg1;
    },
    __wbg_set_method_639e69af35614d36: function(arg0, arg1, arg2) {
      arg0.method = getStringFromWasm0(arg1, arg2);
    },
    __wbg_set_mode_07e051ad8b4e2126: function(arg0, arg1) {
      arg0.mode = __wbindgen_enum_RequestMode[arg1];
    },
    __wbg_set_onmessage_2c118f9979657ab3: function(arg0, arg1) {
      arg0.onmessage = arg1;
    },
    __wbg_set_referrer_413a47ffe5e2e157: function(arg0, arg1, arg2) {
      arg0.referrer = getStringFromWasm0(arg1, arg2);
    },
    __wbg_set_referrer_policy_f3e837a21403cf06: function(arg0, arg1) {
      arg0.referrerPolicy = __wbindgen_enum_ReferrerPolicy[arg1];
    },
    __wbg_set_signal_0b2eee78907e5ba7: function(arg0, arg1) {
      arg0.signal = arg1;
    },
    __wbg_signal_fac908876f45725d: function(arg0) {
      const ret = arg0.signal;
      return ret;
    },
    __wbg_spatialidmap_new: function(arg0) {
      const ret = SpatialIdMap.__wrap(arg0);
      return ret;
    },
    __wbg_spatialidset_new: function(arg0) {
      const ret = SpatialIdSet.__wrap(arg0);
      return ret;
    },
    __wbg_stack_575c4e0918581b9c: function(arg0, arg1) {
      const ret = arg1.stack;
      const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
      const len1 = WASM_VECTOR_LEN;
      getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 1, len1, true);
      getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, ptr1, true);
    },
    __wbg_startWorkers_8b582d57e92bd2d4: function(arg0, arg1, arg2) {
      const ret = startWorkers(arg0, arg1, wbg_rayon_PoolBuilder.__wrap(arg2));
      return ret;
    },
    __wbg_static_accessor_GLOBAL_THIS_003ee833af9699fc: function() {
      const ret = typeof globalThis === "undefined" ? void 0 : globalThis;
      return isLikeNone(ret) ? 0 : addToExternrefTable0(ret);
    },
    __wbg_static_accessor_GLOBAL_e4293fb22cbe77da: function() {
      const ret = typeof global === "undefined" ? void 0 : global;
      return isLikeNone(ret) ? 0 : addToExternrefTable0(ret);
    },
    __wbg_static_accessor_SELF_53bb20457401453d: function() {
      const ret = typeof self === "undefined" ? void 0 : self;
      return isLikeNone(ret) ? 0 : addToExternrefTable0(ret);
    },
    __wbg_static_accessor_WINDOW_b5e0810bfecb7feb: function() {
      const ret = typeof window === "undefined" ? void 0 : window;
      return isLikeNone(ret) ? 0 : addToExternrefTable0(ret);
    },
    __wbg_status_cb85b6c8d1769fa1: function(arg0) {
      const ret = arg0.status;
      return ret;
    },
    __wbg_then_3a4f899454bcf8c9: function(arg0, arg1) {
      const ret = arg0.then(arg1);
      return ret;
    },
    __wbg_then_656f253a5dd7d8ea: function(arg0, arg1, arg2) {
      const ret = arg0.then(arg1, arg2);
      return ret;
    },
    __wbg_then_e3f7f2d365708be8: function(arg0, arg1) {
      const ret = arg0.then(arg1);
      return ret;
    },
    __wbg_url_9fadea28ec624f1d: function(arg0, arg1) {
      const ret = arg1.url;
      const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
      const len1 = WASM_VECTOR_LEN;
      getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 1, len1, true);
      getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, ptr1, true);
    },
    __wbg_value_bfe4d7d3c9cebaa6: function(arg0) {
      const ret = arg0.value;
      return ret;
    },
    __wbg_value_e0f328965e184931: function(arg0) {
      const ret = arg0.value;
      return ret;
    },
    __wbg_waitAsync_44d21aa5306efd6b: function() {
      const ret = Atomics.waitAsync;
      return ret;
    },
    __wbg_waitAsync_8fcbe0cb448a7f98: function(arg0, arg1, arg2) {
      const ret = Atomics.waitAsync(arg0, arg1 >>> 0, arg2);
      return ret;
    },
    __wbindgen_generic_0000000000000001: function(arg0, arg1) {
      const ret = makeMutClosure(arg0, arg1, wasm_bindgen_fd573291e4ab663d___convert__closures_____invoke___wasm_bindgen_fd573291e4ab663d___JsValue__core_2db2046deebb0bd4___result__Result_____wasm_bindgen_fd573291e4ab663d___JsError___true_);
      return ret;
    },
    __wbindgen_generic_0000000000000002: function(arg0, arg1) {
      const ret = makeMutClosure(arg0, arg1, wasm_bindgen_fd573291e4ab663d___convert__closures_____invoke___wasm_bindgen_fd573291e4ab663d___JsValue______true_);
      return ret;
    },
    __wbindgen_generic_0000000000000003: function(arg0, arg1) {
      const ret = makeMutClosure(arg0, arg1, wasm_bindgen_fd573291e4ab663d___convert__closures_____invoke_______true_);
      return ret;
    },
    __wbindgen_generic_0000000000000004: function(arg0) {
      const ret = arg0;
      return ret;
    },
    __wbindgen_generic_0000000000000005: function(arg0, arg1) {
      const ret = getStringFromWasm0(arg0, arg1);
      return ret;
    },
    __wbindgen_init_externref_table: function() {
      const table = wasm.__wbindgen_externrefs;
      table.set(0, void 0);
      table.set(1024, void 0);
      table.set(1025, null);
      table.set(1026, true);
      table.set(1027, false);
    },
    __wbindgen_link_bdfdbb5f216b9442: function(arg0) {
      const val = `onmessage = function (ev) {
                let [ia, index, value] = ev.data;
                ia = new Int32Array(ia.buffer);
                let result = Atomics.wait(ia, index, value);
                postMessage(result);
            };
            `;
      const ret = typeof URL.createObjectURL === "undefined" ? "data:application/javascript," + encodeURIComponent(val) : URL.createObjectURL(new Blob([val], { type: "text/javascript" }));
      const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
      const len1 = WASM_VECTOR_LEN;
      getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 1, len1, true);
      getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, ptr1, true);
    },
    memory: memory || new WebAssembly.Memory({ initial: 21, maximum: 16384, shared: true })
  };
  return {
    __proto__: null,
    "./spatial_id_bg.js": import0
  };
}
function wasm_bindgen_fd573291e4ab663d___convert__closures_____invoke_______true_(arg0, arg1) {
  wasm.wasm_bindgen_fd573291e4ab663d___convert__closures_____invoke_______true_(arg0, arg1);
}
function wasm_bindgen_fd573291e4ab663d___convert__closures_____invoke___wasm_bindgen_fd573291e4ab663d___JsValue______true_(arg0, arg1, arg2) {
  wasm.wasm_bindgen_fd573291e4ab663d___convert__closures_____invoke___wasm_bindgen_fd573291e4ab663d___JsValue______true_(arg0, arg1, arg2);
}
function wasm_bindgen_fd573291e4ab663d___convert__closures_____invoke___wasm_bindgen_fd573291e4ab663d___JsValue__core_2db2046deebb0bd4___result__Result_____wasm_bindgen_fd573291e4ab663d___JsError___true_(arg0, arg1, arg2) {
  const ret = wasm.wasm_bindgen_fd573291e4ab663d___convert__closures_____invoke___wasm_bindgen_fd573291e4ab663d___JsValue__core_2db2046deebb0bd4___result__Result_____wasm_bindgen_fd573291e4ab663d___JsError___true_(arg0, arg1, arg2);
  if (ret[1]) {
    throw takeFromExternrefTable0(ret[0]);
  }
}
function wasm_bindgen_fd573291e4ab663d___convert__closures_____invoke___js_sys_66568a43d4c6a7eb___Function_fn_wasm_bindgen_fd573291e4ab663d___JsValue_____wasm_bindgen_fd573291e4ab663d___sys__Undefined___js_sys_66568a43d4c6a7eb___Function_fn_wasm_bindgen_fd573291e4ab663d___JsValue_____wasm_bindgen_fd573291e4ab663d___sys__Undefined_______true_(arg0, arg1, arg2, arg3) {
  wasm.wasm_bindgen_fd573291e4ab663d___convert__closures_____invoke___js_sys_66568a43d4c6a7eb___Function_fn_wasm_bindgen_fd573291e4ab663d___JsValue_____wasm_bindgen_fd573291e4ab663d___sys__Undefined___js_sys_66568a43d4c6a7eb___Function_fn_wasm_bindgen_fd573291e4ab663d___JsValue_____wasm_bindgen_fd573291e4ab663d___sys__Undefined_______true_(arg0, arg1, arg2, arg3);
}
var __wbindgen_enum_ReferrerPolicy = ["", "no-referrer", "no-referrer-when-downgrade", "origin", "origin-when-cross-origin", "unsafe-url", "same-origin", "strict-origin", "strict-origin-when-cross-origin"];
var __wbindgen_enum_RequestCache = ["default", "no-store", "reload", "no-cache", "force-cache", "only-if-cached"];
var __wbindgen_enum_RequestCredentials = ["omit", "same-origin", "include"];
var __wbindgen_enum_RequestMode = ["same-origin", "no-cors", "cors", "navigate"];
var HttpIterFinalization = typeof FinalizationRegistry === "undefined" ? { register: () => {
}, unregister: () => {
} } : new FinalizationRegistry((ptr) => wasm.__wbg_httpiter_free(ptr, 1));
var HttpSpatialIdMapFinalization = typeof FinalizationRegistry === "undefined" ? { register: () => {
}, unregister: () => {
} } : new FinalizationRegistry((ptr) => wasm.__wbg_httpspatialidmap_free(ptr, 1));
var QueryFinalization = typeof FinalizationRegistry === "undefined" ? { register: () => {
}, unregister: () => {
} } : new FinalizationRegistry((ptr) => wasm.__wbg_query_free(ptr, 1));
var SpatialIdMapFinalization = typeof FinalizationRegistry === "undefined" ? { register: () => {
}, unregister: () => {
} } : new FinalizationRegistry((ptr) => wasm.__wbg_spatialidmap_free(ptr, 1));
var SpatialIdSetFinalization = typeof FinalizationRegistry === "undefined" ? { register: () => {
}, unregister: () => {
} } : new FinalizationRegistry((ptr) => wasm.__wbg_spatialidset_free(ptr, 1));
var wbg_rayon_PoolBuilderFinalization = typeof FinalizationRegistry === "undefined" ? { register: () => {
}, unregister: () => {
} } : new FinalizationRegistry((ptr) => wasm.__wbg_wbg_rayon_poolbuilder_free(ptr, 1));
function addToExternrefTable0(obj) {
  const idx = wasm.__externref_table_alloc();
  wasm.__wbindgen_externrefs.set(idx, obj);
  return idx;
}
function _assertClass(instance, klass) {
  if (!(instance instanceof klass)) {
    throw new Error(`expected instance of ${klass.name}`);
  }
}
var CLOSURE_DTORS = typeof FinalizationRegistry === "undefined" ? { register: () => {
}, unregister: () => {
} } : new FinalizationRegistry((state) => wasm.__wbindgen_destroy_closure(state.a, state.b));
function debugString(val) {
  switch (typeof val) {
    // primitive types
    case "number":
    case "boolean":
    case "undefined":
      return `${val}`;
    case "string":
      return JSON.stringify(val);
    case "bigint":
      return `${val}n`;
    case "symbol":
      return val.description !== void 0 ? `Symbol(${val.description})` : "Symbol";
    case "function":
      return typeof val.name === "string" && val.name !== "" ? `Function(${val.name})` : "Function";
    case "object": {
      if (val === null) {
        return "null";
      }
      if (Array.isArray(val)) {
        return "[" + Array.from(val, debugString).join(", ") + "]";
      }
      if (val instanceof Error) {
        return `${val.name}: ${val.message}
${val.stack}`;
      }
      const toStringOutput = toString.call(val);
      const className = _optionalChain([/\[object ([^\]]+)\]/, 'access', _6 => _6.exec, 'call', _7 => _7(toStringOutput), 'optionalAccess', _8 => _8[1]]);
      if (className === void 0) {
        return toStringOutput;
      }
      if (className === "Object") {
        try {
          return "Object(" + JSON.stringify(val) + ")";
        } catch (_) {
          return "Object";
        }
      }
      return className;
    }
  }
}
function getArrayF64FromWasm0(ptr, len) {
  ptr = ptr >>> 0;
  return getFloat64ArrayMemory0().subarray(ptr / 8, ptr / 8 + len);
}
function getArrayU32FromWasm0(ptr, len) {
  ptr = ptr >>> 0;
  return getUint32ArrayMemory0().subarray(ptr / 4, ptr / 4 + len);
}
function getArrayU8FromWasm0(ptr, len) {
  ptr = ptr >>> 0;
  return getUint8ArrayMemory0().subarray(ptr / 1, ptr / 1 + len);
}
var cachedDataViewMemory0 = null;
function getDataViewMemory0() {
  if (cachedDataViewMemory0 === null || cachedDataViewMemory0.buffer !== wasm.memory.buffer) {
    cachedDataViewMemory0 = new DataView(wasm.memory.buffer);
  }
  return cachedDataViewMemory0;
}
var cachedFloat64ArrayMemory0 = null;
function getFloat64ArrayMemory0() {
  if (cachedFloat64ArrayMemory0 === null || cachedFloat64ArrayMemory0.buffer !== wasm.memory.buffer) {
    cachedFloat64ArrayMemory0 = new Float64Array(wasm.memory.buffer);
  }
  return cachedFloat64ArrayMemory0;
}
function getStringFromWasm0(ptr, len) {
  ptr = ptr >>> 0;
  return decodeText(getUint8ArrayMemory0().subarray(ptr, ptr + len));
}
var cachedUint32ArrayMemory0 = null;
function getUint32ArrayMemory0() {
  if (cachedUint32ArrayMemory0 === null || cachedUint32ArrayMemory0.buffer !== wasm.memory.buffer) {
    cachedUint32ArrayMemory0 = new Uint32Array(wasm.memory.buffer);
  }
  return cachedUint32ArrayMemory0;
}
var cachedUint8ArrayMemory0 = null;
function getUint8ArrayMemory0() {
  if (cachedUint8ArrayMemory0 === null || cachedUint8ArrayMemory0.buffer !== wasm.memory.buffer) {
    cachedUint8ArrayMemory0 = new Uint8Array(wasm.memory.buffer);
  }
  return cachedUint8ArrayMemory0;
}
function handleError(f, args) {
  try {
    return f.apply(this, args);
  } catch (e) {
    const idx = addToExternrefTable0(e);
    wasm.__wbindgen_exn_store(idx);
  }
}
function isLikeNone(x) {
  return x === void 0 || x === null;
}
function makeMutClosure(arg0, arg1, f) {
  const state = { a: arg0, b: arg1, cnt: 1 };
  const real = (...args) => {
    state.cnt++;
    const a = state.a;
    state.a = 0;
    try {
      return f(a, state.b, ...args);
    } finally {
      state.a = a;
      real._wbg_cb_unref();
    }
  };
  real._wbg_cb_unref = () => {
    if (--state.cnt === 0) {
      wasm.__wbindgen_destroy_closure(state.a, state.b);
      state.a = 0;
      CLOSURE_DTORS.unregister(state);
    }
  };
  CLOSURE_DTORS.register(real, state, state);
  return real;
}
function passArray32ToWasm0(arg, malloc) {
  const ptr = malloc(arg.length * 4, 4) >>> 0;
  getUint32ArrayMemory0().set(arg, ptr / 4);
  WASM_VECTOR_LEN = arg.length;
  return ptr;
}
function passArrayF64ToWasm0(arg, malloc) {
  const ptr = malloc(arg.length * 8, 8) >>> 0;
  getFloat64ArrayMemory0().set(arg, ptr / 8);
  WASM_VECTOR_LEN = arg.length;
  return ptr;
}
function passArrayJsValueToWasm0(array, malloc) {
  const ptr = malloc(array.length * 4, 4) >>> 0;
  for (let i = 0; i < array.length; i++) {
    const add = addToExternrefTable0(array[i]);
    getDataViewMemory0().setUint32(ptr + 4 * i, add, true);
  }
  WASM_VECTOR_LEN = array.length;
  return ptr;
}
function passStringToWasm0(arg, malloc, realloc) {
  if (realloc === void 0) {
    const buf = cachedTextEncoder.encode(arg);
    const ptr2 = malloc(buf.length, 1) >>> 0;
    getUint8ArrayMemory0().subarray(ptr2, ptr2 + buf.length).set(buf);
    WASM_VECTOR_LEN = buf.length;
    return ptr2;
  }
  let len = arg.length;
  let ptr = malloc(len, 1) >>> 0;
  const mem = getUint8ArrayMemory0();
  let offset = 0;
  for (; offset < len; offset++) {
    const code = arg.charCodeAt(offset);
    if (code > 127) break;
    mem[ptr + offset] = code;
  }
  if (offset !== len) {
    if (offset !== 0) {
      arg = arg.slice(offset);
    }
    ptr = realloc(ptr, len, len = offset + arg.length * 3, 1) >>> 0;
    const view = getUint8ArrayMemory0().subarray(ptr + offset, ptr + len);
    const ret = cachedTextEncoder.encodeInto(arg, view);
    offset += ret.written;
    ptr = realloc(ptr, len, offset, 1) >>> 0;
  }
  WASM_VECTOR_LEN = offset;
  return ptr;
}
function takeFromExternrefTable0(idx) {
  const value = wasm.__wbindgen_externrefs.get(idx);
  wasm.__externref_table_dealloc(idx);
  return value;
}
var cachedTextDecoder = typeof TextDecoder !== "undefined" ? new TextDecoder("utf-8", { ignoreBOM: true }) : void 0;
if (cachedTextDecoder) cachedTextDecoder.decode();
var MAX_SAFARI_DECODE_BYTES = 2146435072;
var numBytesDecoded = 0;
function decodeText(bytes) {
  numBytesDecoded += bytes.length;
  if (numBytesDecoded >= MAX_SAFARI_DECODE_BYTES) {
    cachedTextDecoder = new TextDecoder("utf-8", { ignoreBOM: true });
    cachedTextDecoder.decode();
    numBytesDecoded = bytes.length;
  }
  return cachedTextDecoder.decode(bytes.slice());
}
var cachedTextEncoder = typeof TextEncoder !== "undefined" ? new TextEncoder() : void 0;
if (cachedTextEncoder) {
  cachedTextEncoder.encodeInto = function(arg, view) {
    const buf = cachedTextEncoder.encode(arg);
    view.set(buf);
    return {
      read: arg.length,
      written: buf.length
    };
  };
}
var WASM_VECTOR_LEN = 0;
var wasmModule;
var wasmInstance;
var wasm;
function __wbg_finalize_init(instance, module, thread_stack_size) {
  wasmInstance = instance;
  wasm = instance.exports;
  wasmModule = module;
  cachedDataViewMemory0 = null;
  cachedFloat64ArrayMemory0 = null;
  cachedUint32ArrayMemory0 = null;
  cachedUint8ArrayMemory0 = null;
  if (typeof thread_stack_size !== "undefined" && (typeof thread_stack_size !== "number" || thread_stack_size === 0 || thread_stack_size % 65536 !== 0)) {
    throw new Error("invalid stack size");
  }
  wasm.__wbindgen_start(thread_stack_size);
  return wasm;
}
async function __wbg_load(module, imports) {
  if (typeof Response === "function" && module instanceof Response) {
    if (!module.ok) {
      throw new Error(`failed to fetch Wasm: ${module.status} ${module.statusText} fetching '${module.url}'`);
    }
    if (typeof WebAssembly.instantiateStreaming === "function") {
      try {
        return await WebAssembly.instantiateStreaming(module, imports);
      } catch (e) {
        const validResponse = expectedResponseType(module.type);
        if (validResponse && module.headers.get("Content-Type") !== "application/wasm") {
          console.warn("`WebAssembly.instantiateStreaming` failed because your server does not serve Wasm with `application/wasm` MIME type. Falling back to `WebAssembly.instantiate` which is slower. Original error:\n", e);
        } else {
          throw e;
        }
      }
    }
    const bytes = await module.arrayBuffer();
    return await WebAssembly.instantiate(bytes, imports);
  } else {
    const instance = await WebAssembly.instantiate(module, imports);
    if (instance instanceof WebAssembly.Instance) {
      return { instance, module };
    } else {
      return instance;
    }
  }
  function expectedResponseType(type) {
    switch (type) {
      case "basic":
      case "cors":
      case "default":
        return true;
    }
    return false;
  }
}
function initSync(module, memory) {
  if (wasm !== void 0) return wasm;
  let thread_stack_size;
  if (module !== void 0) {
    if (Object.getPrototypeOf(module) === Object.prototype) {
      ({ module, memory, thread_stack_size } = module);
    } else {
      console.warn("using deprecated parameters for `initSync()`; pass a single object instead");
    }
  }
  const imports = __wbg_get_imports(memory);
  if (!(module instanceof WebAssembly.Module)) {
    module = new WebAssembly.Module(module);
  }
  const instance = new WebAssembly.Instance(module, imports);
  return __wbg_finalize_init(instance, module, thread_stack_size);
}
var __wbg_init_promise;
async function __wbg_init(module_or_path, memory) {
  if (wasm !== void 0) return wasm;
  if (__wbg_init_promise === void 0) {
    __wbg_init_promise = __wbg_init_once(module_or_path, memory);
    __wbg_init_promise.catch(() => {
      __wbg_init_promise = void 0;
    });
  }
  return __wbg_init_promise;
}
async function __wbg_init_once(module_or_path, memory) {
  let thread_stack_size;
  if (module_or_path !== void 0) {
    if (Object.getPrototypeOf(module_or_path) === Object.prototype) {
      ({ module_or_path, memory, thread_stack_size } = module_or_path);
    } else {
      console.warn("using deprecated parameters for the initialization function; pass a single object instead");
    }
  }
  const imports = __wbg_get_imports(memory);
  if (typeof module_or_path === "string" || typeof Request === "function" && module_or_path instanceof Request || typeof URL === "function" && module_or_path instanceof URL) {
    module_or_path = fetch(module_or_path);
  }
  const { instance, module } = await __wbg_load(await module_or_path, imports);
  return __wbg_finalize_init(instance, module, thread_stack_size);
}


























exports.HttpIter = HttpIter; exports.HttpSpatialIdMap = HttpSpatialIdMap; exports.Query = Query; exports.SpatialIdMap = SpatialIdMap; exports.SpatialIdSet = SpatialIdSet; exports.default = __wbg_init; exports.geometryCylinderCoverRangeIds = geometryCylinderCoverRangeIds; exports.geometryCylinderCoverSingleIds = geometryCylinderCoverSingleIds; exports.geometryCylinderRoughSurfacesWithZ = geometryCylinderRoughSurfacesWithZ; exports.geometryLineCoverSingleIds = geometryLineCoverSingleIds; exports.geometryPolygonCoverSingleIds = geometryPolygonCoverSingleIds; exports.geometryPolygonCreate = geometryPolygonCreate; exports.geometryPolygonExpandTriangles = geometryPolygonExpandTriangles; exports.geometrySolidCoverRangeIds = geometrySolidCoverRangeIds; exports.geometrySolidCoverSingleIds = geometrySolidCoverSingleIds; exports.geometrySolidValidate = geometrySolidValidate; exports.geometrySphereCoverSingleIds = geometrySphereCoverSingleIds; exports.geometryTriangleArea = geometryTriangleArea; exports.geometryTriangleCoverSingleIds = geometryTriangleCoverSingleIds; exports.geometryTubeCoverSingleIds = geometryTubeCoverSingleIds; exports.initSync = initSync; exports.initThreadPool = initThreadPool; exports.start = start; exports.wbg_rayon_PoolBuilder = wbg_rayon_PoolBuilder; exports.wbg_rayon_start_worker = wbg_rayon_start_worker;
//# sourceMappingURL=spatial_id-IDOCWJUS.cjs.map