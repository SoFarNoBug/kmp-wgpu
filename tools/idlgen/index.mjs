#!/usr/bin/env node
// kmp-wgpu 0.9 IDL generator (zero dependencies).
// Parses the vendored WebGPU 1.0 IDL snapshot and emits generated Kotlin data types,
// binary codecs (TLV), feature/limits tables, and the IDL coverage ledger.
import fs from 'node:fs';
import path from 'node:path';

const ROOT = path.resolve(import.meta.dirname, '../..');
const IDL_PATH = path.join(ROOT, 'docs/idl/webgpu.idl');
const OUT_DIR = path.join(ROOT, 'kmp-wgpu/src/commonMain/kotlin/com/jlj/kmp/wgpu');
const LEDGER_PATH = path.join(ROOT, 'docs/idl-coverage.md');
const API_REF_PATH = path.join(ROOT, 'docs/api-reference.md');

// Extra (non-WebGPU) feature names exposed alongside GPUFeatureName (ADR 0011).
export const NATIVE_EXTENSION_FEATURES = [
  'wgpu-timestamp-query-inside-encoders',
  'timestamp-query-inside-passes',
  'pipeline-statistics-query',
  'multiview',
  'immediates',
];

const KOTLIN_HARD_KEYWORDS = new Set([
  'as', 'break', 'class', 'continue', 'do', 'else', 'false', 'for', 'fun', 'if', 'in',
  'interface', 'is', 'null', 'object', 'package', 'return', 'super', 'this', 'throw',
  'true', 'try', 'typealias', 'typeof', 'val', 'var', 'when', 'while',
]);

function kname(name) {
  return KOTLIN_HARD_KEYWORDS.has(name) ? `\`${name}\`` : name;
}

// ---------------------------------------------------------------- parser

function stripComments(s) {
  return s.replace(/\/\*[\s\S]*?\*\//g, '').replace(/\/\/[^\n]*/g, '');
}

function norm(s) {
  return s.replace(/\s+/g, ' ').trim();
}

function findMatching(s, start, open, close) {
  let depth = 0;
  for (let i = start; i < s.length; i++) {
    const c = s[i];
    if (c === '"') {
      i++;
      while (i < s.length && s[i] !== '"') {
        if (s[i] === '\\') i++;
        i++;
      }
      continue;
    }
    if (c === open) depth++;
    else if (c === close) {
      depth--;
      if (depth === 0) return i;
    }
  }
  throw new Error(`unbalanced ${open} at ${start}`);
}

function splitTopLevel(s, sep) {
  const out = [];
  let start = 0;
  let angle = 0, paren = 0, bracket = 0;
  for (let i = 0; i < s.length; i++) {
    const c = s[i];
    if (c === '"') {
      i++;
      while (i < s.length && s[i] !== '"') {
        if (s[i] === '\\') i++;
        i++;
      }
      continue;
    }
    if (c === '<') angle++;
    else if (c === '>') angle--;
    else if (c === '(') paren++;
    else if (c === ')') paren--;
    else if (c === '[') bracket++;
    else if (c === ']') bracket--;
    else if (c === sep && angle === 0 && paren === 0 && bracket === 0) {
      out.push(s.slice(start, i));
      start = i + 1;
    }
  }
  out.push(s.slice(start));
  return out.map((x) => x.trim()).filter((x) => x.length > 0);
}

function stripLeadingAttrs(s) {
  let t = s.trim();
  while (t.startsWith('[')) {
    const end = findMatching(t, 0, '[', ']');
    t = t.slice(end + 1).trim();
  }
  return t;
}

function parseParams(str) {
  if (!norm(str)) return [];
  return splitTopLevel(str, ',').map((raw) => {
    let s = raw.trim();
    let attrs = [];
    while (s.startsWith('[')) {
      const end = findMatching(s, 0, '[', ']');
      attrs.push(s.slice(1, end));
      s = s.slice(end + 1).trim();
    }
    let optional = false;
    if (s.startsWith('optional ')) {
      optional = true;
      s = s.slice('optional '.length).trim();
    }
    let def = null;
    const eq = s.indexOf('=');
    if (eq >= 0) {
      def = s.slice(eq + 1).trim();
      s = s.slice(0, eq).trim();
    }
    const m = norm(s).match(/^(.+?)\s+(\w+)$/);
    if (!m) throw new Error(`unparsed param: ${raw}`);
    return { attrs, optional, type: m[1].trim(), name: m[2], def };
  });
}

function parseIDL(text) {
  const s = stripComments(text);
  const model = {
    interfaces: new Map(),
    mixins: new Map(),
    partials: new Map(),
    dictionaries: new Map(),
    enums: new Map(),
    namespaces: new Map(),
    typedefs: new Map(),
    includes: [],
    order: [],
  };
  let i = 0;
  while (i < s.length) {
    while (i < s.length && /\s/.test(s[i])) i++;
    if (i >= s.length) break;
    // leading attributes
    while (s[i] === '[') {
      const end = findMatching(s, i, '[', ']');
      i = end + 1;
      while (i < s.length && /\s/.test(s[i])) i++;
    }
    if (s.startsWith('includes', i)) {
      // not expected as declaration start
    }
    if (s.startsWith('interface', i)) {
      let j = i + 'interface'.length;
      let isMixin = false;
      if (/^\s+mixin\s/.test(s.slice(j, j + 16))) {
        isMixin = true;
        j += 7;
      }
      const brace = s.indexOf('{', j);
      const head = norm(s.slice(j, brace));
      const parentMatch = head.match(/^(\w+)(?:\s*:\s*(\w+))?$/);
      if (!parentMatch) throw new Error(`bad interface head: ${head}`);
      const name = parentMatch[1];
      const parent = parentMatch[2] || null;
      const end = findMatching(s, brace, '{', '}');
      const body = s.slice(brace + 1, end);
      const decl = { kind: isMixin ? 'mixin' : 'interface', name, parent, members: parseInterfaceBody(body) };
      (isMixin ? model.mixins : model.interfaces).set(name, decl);
      model.order.push(decl);
      i = end + 1;
      // consume ;
      while (i < s.length && s[i] !== ';') i++;
      i++;
    } else if (s.startsWith('partial', i)) {
      let j = i + 'partial'.length;
      const brace = s.indexOf('{', j);
      const head = norm(s.slice(j, brace));
      const m = head.match(/^interface\s+(\w+)$/);
      if (!m) throw new Error(`bad partial head: ${head}`);
      const end = findMatching(s, brace, '{', '}');
      const body = s.slice(brace + 1, end);
      const arr = model.partials.get(m[1]) || [];
      arr.push(...parseInterfaceBody(body));
      model.partials.set(m[1], arr);
      i = end + 1;
      while (i < s.length && s[i] !== ';') i++;
      i++;
    } else if (s.startsWith('dictionary', i)) {
      let j = i + 'dictionary'.length;
      const brace = s.indexOf('{', j);
      const head = norm(s.slice(j, brace));
      const m = head.match(/^(\w+)(?:\s*:\s*(\w+))?$/);
      if (!m) throw new Error(`bad dictionary head: ${head}`);
      const end = findMatching(s, brace, '{', '}');
      const body = s.slice(brace + 1, end);
      const decl = { kind: 'dictionary', name: m[1], parent: m[2] || null, members: parseDictionaryBody(body) };
      model.dictionaries.set(decl.name, decl);
      model.order.push(decl);
      i = end + 1;
      while (i < s.length && s[i] !== ';') i++;
      i++;
    } else if (s.startsWith('enum', i)) {
      let j = i + 'enum'.length;
      const brace = s.indexOf('{', j);
      const name = norm(s.slice(j, brace));
      const end = findMatching(s, brace, '{', '}');
      const body = s.slice(brace + 1, end);
      const values = splitTopLevel(body, ',').map((v) => v.trim()).filter(Boolean).map((v) => {
        const mm = v.match(/^"([^"]*)"$/);
        if (!mm) throw new Error(`bad enum value ${v} in ${name}`);
        return mm[1];
      });
      const decl = { kind: 'enum', name, values };
      model.enums.set(name, decl);
      model.order.push(decl);
      i = end + 1;
      while (i < s.length && s[i] !== ';') i++;
      i++;
    } else if (s.startsWith('namespace', i)) {
      let j = i + 'namespace'.length;
      const brace = s.indexOf('{', j);
      const name = norm(s.slice(j, brace));
      const end = findMatching(s, brace, '{', '}');
      const body = s.slice(brace + 1, end);
      const consts = [];
      for (const m of body.matchAll(/const\s+(\w+)\s+(\w+)\s*=\s*([^;]+);/g)) {
        consts.push({ type: m[1], name: m[2], value: m[3].trim() });
      }
      const decl = { kind: 'namespace', name, consts };
      model.namespaces.set(name, decl);
      model.order.push(decl);
      i = end + 1;
      while (i < s.length && s[i] !== ';') i++;
      i++;
    } else if (s.startsWith('typedef', i)) {
      let j = i + 'typedef'.length;
      const end = s.indexOf(';', j);
      const stmt = norm(s.slice(j, end));
      const m = stmt.match(/^(.+?)\s+(\w+)$/);
      if (!m) throw new Error(`bad typedef: ${stmt}`);
      const decl = { kind: 'typedef', name: m[2], type: m[1].trim() };
      model.typedefs.set(decl.name, decl);
      model.order.push(decl);
      i = end + 1;
    } else if (/^\w+\s+includes\s+\w+\s*;/.test(s.slice(i))) {
      const end = s.indexOf(';', i);
      const m = norm(s.slice(i, end)).match(/^(\w+)\s+includes\s+(\w+)$/);
      model.includes.push({ target: m[1], mixin: m[2] });
      i = end + 1;
    } else {
      throw new Error(`unexpected IDL at: ${s.slice(i, i + 80)}`);
    }
  }
  return model;
}

function parseInterfaceBody(body) {
  const members = [];
  let i = 0;
  while (i < body.length) {
    while (i < body.length && /\s/.test(body[i])) i++;
    if (i >= body.length) break;
    // read statement until top-level ';'
    let start = i;
    let angle = 0, paren = 0, bracket = 0;
    for (; i < body.length; i++) {
      const c = body[i];
      if (c === '<') angle++;
      else if (c === '>') angle--;
      else if (c === '(') paren++;
      else if (c === ')') paren--;
      else if (c === '[') bracket++;
      else if (c === ']') bracket--;
      else if (c === ';' && angle === 0 && paren === 0 && bracket === 0) break;
    }
    const stmt = norm(body.slice(start, i));
    i++;
    if (!stmt) continue;
    let s = stmt;
    while (s.startsWith('[')) {
      const end = findMatching(s, 0, '[', ']');
      s = s.slice(end + 1).trim();
    }
    if (s.startsWith('constructor')) {
      members.push({ kind: 'constructor', params: parseParams(s.slice(s.indexOf('(') + 1, findMatching(s, s.indexOf('('), '(', ')'))) });
      continue;
    }
    const setlike = s.match(/^readonly\s+setlike\s*<\s*(.+?)\s*>$/);
    if (setlike) {
      members.push({ kind: 'setlike', type: setlike[1].trim() });
      continue;
    }
    const attr = s.match(/^(static\s+)?(readonly\s+)?attribute\s+(.+?)\s+(\w+)$/);
    if (attr) {
      members.push({ kind: 'attribute', readonly: !!attr[2], static: !!attr[1], type: attr[3].trim(), name: attr[4] });
      continue;
    }
    const parenIdx = s.indexOf('(');
    if (parenIdx >= 0) {
      const close = findMatching(s, parenIdx, '(', ')');
      let head = norm(s.slice(0, parenIdx));
      let isStatic = false;
      if (head.startsWith('static ')) {
        isStatic = true;
        head = head.slice(7).trim();
      }
      const m = head.match(/^(.+?)\s+(\w+)$/);
      if (!m) throw new Error(`bad operation: ${stmt}`);
      members.push({
        kind: 'operation',
        static: isStatic,
        returnType: m[1].trim(),
        name: m[2],
        params: parseParams(s.slice(parenIdx + 1, close)),
      });
      continue;
    }
    throw new Error(`unparsed interface member: ${stmt}`);
  }
  return members;
}

function parseDictionaryBody(body) {
  const members = [];
  for (const raw of splitTopLevel(body, ';')) {
    const s = norm(raw);
    if (!s) continue;
    const m = s.match(/^(required\s+)?(.+?)\s+(\w+)(?:\s*=\s*(.+))?$/);
    if (!m) throw new Error(`unparsed dictionary member: ${s}`);
    let type = m[2].trim();
    while (type.startsWith('[')) {
      const end = findMatching(type, 0, '[', ']');
      type = type.slice(end + 1).trim();
    }
    members.push({ required: !!m[1], type, name: m[3], def: m[4] !== undefined ? m[4].trim() : null });
  }
  return members;
}

// ---------------------------------------------------------------- type system

const NUMERIC_TYPEDEFS = {
  GPUBufferUsageFlags: 'Int',
  GPUMapModeFlags: 'Int',
  GPUTextureUsageFlags: 'Int',
  GPUShaderStageFlags: 'Int',
  GPUColorWriteFlags: 'Int',
  GPUBufferDynamicOffset: 'Int',
  GPUStencilValue: 'Int',
  GPUSampleMask: 'Int',
  GPUDepthBias: 'Int',
  GPUSize64: 'Long',
  GPUIntegerCoordinate: 'Int',
  GPUIndex32: 'Int',
  GPUSize32: 'Int',
  GPUSignedOffset32: 'Int',
  GPUSize64Out: 'Long',
  GPUIntegerCoordinateOut: 'Int',
  GPUSize32Out: 'Int',
  GPUFlagsConstant: 'Int',
  GPUPipelineConstantValue: 'Double',
};

// Union typedefs mapped to hand-written support types.
const UNION_TYPEDEF_TYPES = {
  GPUBindingResource: 'GPUBindingResource',
  GPUCopyExternalImageSource: 'ExternalImageSource',
  GPUColor: 'GPUColor',
  GPUOrigin2D: 'GPUOrigin2D',
  GPUOrigin3D: 'GPUOrigin3D',
  GPUExtent3D: 'GPUExtent3D',
};

const SPECIAL_TYPE_EMIT = {
  GPUColor: 'writeGPUColor',
  GPUOrigin2D: 'writeGPUOrigin2D',
  GPUOrigin3D: 'writeGPUOrigin3D',
  GPUExtent3D: 'writeGPUExtent3D',
  ExternalImageSource: 'writeExternalImageSource',
  GPUTextureOrView: 'writeGPUTextureOrView',
  GPUBindingResource: 'writeGPUBindingResource',
  CanvasToneMapping: 'writeCanvasToneMapping',
};

function enumClassName(idlName) {
  return idlName === 'GPUFeatureName' ? 'Feature' : idlName;
}

function enumConstName(value) {
  let s = value.replace(/[^A-Za-z0-9]+/g, '_').toUpperCase();
  if (/^[0-9]/.test(s)) s = 'D' + s;
  return s;
}

function resolveTypedef(model, expr) {
  let t = norm(expr);
  let nullable = false;
  if (t.endsWith('?')) {
    nullable = true;
    t = t.slice(0, -1).trim();
  }
  // tuple parenthesized simple
  return { t, nullable };
}


function mappedKotlinType(model, expr) {
  // Accept already-resolved Kotlin primitive/helper names during recursive emission.
  const prim = {
    String: 'string', Boolean: 'bool', Int: 'int', Long: 'long', Float: 'float', Double: 'double',
    ByteArray: 'bytes', Unit: 'unit',
  };
  if (prim[expr]) return { kind: prim[expr], kt: expr, nullable: false };
  if (expr === 'ExternalImageSource') return { kind: 'special', kt: expr, nullable: false };
  if (['GPUColor', 'GPUOrigin2D', 'GPUOrigin3D', 'GPUExtent3D', 'CanvasToneMapping', 'GPUTextureOrView', 'GPUBindingResource'].includes(expr)) {
    return { kind: 'special', kt: expr, nullable: false };
  }
  for (const k of model.enums.keys()) if (enumClassName(k) === expr) return { kind: 'enum', kt: expr, nullable: false, idl: k };
  if (model.dictionaries.has(expr)) return { kind: 'dict', kt: expr, nullable: false };
  if (model.interfaces.has(expr)) return { kind: 'iface', kt: expr, nullable: false };
  return null;
}

function resolveType(model, raw, opts = {}) {
  let s = norm(raw);
  let nullable = false;
  if (s.endsWith('?')) {
    nullable = true;
    s = s.slice(0, -1).trim();
  }
  const mk = (kind, kt, extra = {}) => {
    const { nullable: extraNullable, ...rest } = extra;
    return { kind, kt, nullable: nullable || !!opts.nullable || !!extraNullable, ...rest };
  };
  if (s.startsWith('(') && s.endsWith(')')) {
    const inner = norm(s.slice(1, -1));
    const members = inner.split(/\s+or\s+/).map((x) => norm(x).replace(/^\((.*)\)$/, '$1').trim());
    const key = members.slice().sort().join('|');
    if (key === 'GPUAutoLayoutMode|GPUPipelineLayout') return mk('autoLayout', 'GPUPipelineLayout', { nullable: true });
    if (key === 'GPUTexture|GPUTextureView') return mk('special', 'GPUTextureOrView');
    if (key === 'HTMLVideoElement|VideoFrame') return mk('special', 'ExternalImageSource');
    if (key === 'GPUColorDict|sequence<double>') return mk('special', 'GPUColor');
    if (key === 'GPUOrigin2DDict|sequence<GPUIntegerCoordinate>') return mk('special', 'GPUOrigin2D');
    if (key === 'GPUOrigin3DDict|sequence<GPUIntegerCoordinate>') return mk('special', 'GPUOrigin3D');
    if (key === 'GPUExtent3DDict|sequence<GPUIntegerCoordinate>') return mk('special', 'GPUExtent3D');
    if (members.includes('GPUSampler') && members.includes('GPUBufferBinding')) return mk('special', 'GPUBindingResource');
    if (members.some((x) => x === 'ImageBitmap' || x === 'OffscreenCanvas')) return mk('special', 'ExternalImageSource');
    if (key === 'GPUSize64|undefined') return mk('long', 'Long', { nullable: true });
    throw new Error(`unmapped union: ${inner}`);
  }
  const seq = s.match(/^sequence<(.+)>$/);
  if (seq) {
    const inner = resolveType(model, seq[1]);
    const kt = `List<${inner.kt}${inner.nullable ? '?' : ''}>`;
    return mk('list', kt, { inner });
  }
  const fa = s.match(/^FrozenArray<(.+)>$/);
  if (fa) {
    const inner = resolveType(model, fa[1]);
    return mk('list', `List<${inner.kt}${inner.nullable ? '?' : ''}>`, { inner });
  }
  const rec = s.match(/^record<\s*[^,]+\s*,\s*(.+)>$/);
  if (rec) {
    const inner = resolveType(model, rec[1]);
    return mk('map', `Map<String, ${inner.kt}${inner.nullable ? '?' : ''}>`, { inner });
  }
  const prom = s.match(/^Promise<(.+)>$/);
  if (prom) return resolveType(model, prom[1], opts);
  if (s.includes(' or ')) {
    if (s.includes('GPUProgrammableStage')) {}
    throw new Error(`unhandled inline union: ${s}`);
  }
  const mapped = mappedKotlinType(model, s);
  if (mapped) return mk(mapped.kind, mapped.kt, mapped);
  if (s === 'DOMString' || s === 'USVString' || s === 'PredefinedColorSpace') return mk('string', 'String');
  if (s === 'boolean') return mk('bool', 'Boolean');
  if (s === 'double') return mk('double', 'Double');
  if (s === 'float') return mk('float', 'Float');
  if (s === 'unsigned long' || s === 'long' || s === 'unsigned short') return mk('int', 'Int');
  if (s === 'unsigned long long') return mk('long', 'Long');
  if (s === 'undefined' || s === 'void') return mk('unit', 'Unit');
  if (s === 'ArrayBuffer' || s === 'BufferSource' || s === 'AllowSharedBufferSource' || s === 'Uint32Array') return mk('bytes', 'ByteArray');
  if (s === 'CanvasToneMapping') return mk('special', 'CanvasToneMapping');
  if (s === 'GPUAutoLayoutMode') return mk('string', 'String');
  if (s === 'EventHandler') return mk('fn', '(GPUError) -> Unit');
  if (NUMERIC_TYPEDEFS[s]) {
    const kt = NUMERIC_TYPEDEFS[s];
    const kind = kt === 'Int' ? 'int' : kt === 'Long' ? 'long' : kt === 'Double' ? 'double' : 'int';
    return mk(kind, kt);
  }
  if (UNION_TYPEDEF_TYPES[s]) return mk('special', UNION_TYPEDEF_TYPES[s]);
  const en = [...model.enums.keys()].find((k) => k === s);
  if (en) return mk('enum', enumClassName(en), { idl: en });
  if (model.dictionaries.has(s)) return mk('dict', s);
  if (model.interfaces.has(s)) return mk('iface', s);
  if (model.typedefs.has(s)) {
    const td = model.typedefs.get(s);
    return resolveType(model, td.type, { nullable: nullable || !!opts.nullable });
  }
  throw new Error(`unmapped IDL type: ${s}`);
}

function kotlinType(model, exprRaw, opts = {}) {
  const r = resolveType(model, exprRaw, opts);
  return { type: `${r.kt}${r.nullable ? '?' : ''}`, nullable: r.nullable };
}

// ---------------------------------------------------------------- Kotlin emitter

function defaultKotlinValue(model, typeExpr, defRaw, kt) {
  const def = defRaw;
  const { type } = kt;
  if (def === 'null') return 'null';
  if (def === 'undefined') return 'null';
  if (def === '[]') return 'emptyList()';
  if (def === '{}') {
    if (type.startsWith('Map<')) return 'emptyMap()';
    if (['GPUOrigin2D','GPUOrigin3D','CanvasToneMapping','GPUColor','GPUExtent3D','GPUTextureOrView','ExternalImageSource','GPUBindingResource'].includes(type.replace('?',''))) return `${type.replace('?','')}()`;
    if (type.endsWith('?')) {
      const base = type.slice(0, -1);
      return model.dictionaries.has(base) ? `${base}()` : 'null';
    }
    if (model.dictionaries.has(type)) return `${type}()`;
    return 'emptyMap()';
  }
  if (/^-?(0x[0-9A-Fa-f]+|\d+(\.\d+)?)$/.test(def)) {
    if (type === 'Int' || type === 'Int?') return def.startsWith('0x') ? `${def}.toInt()` : def;
    if (type === 'Long' || type === 'Long?') return `${def}L`;
    if (type === 'Float' || type === 'Float?') return `${def}f`;
    if (type === 'Double' || type === 'Double?') return `${def}.0`.replace(/\.0\.0$/, '.0');
    return def;
  }
  if (def === 'true' || def === 'false') return def;
  if (def.startsWith('"') && def.endsWith('"')) {
    const raw = def.slice(1, -1);
    // enum type?
    const m = /^(GPUTextureFormat|GPU.*)$/.exec(type.replace('?', ''));
    if (m && model.enums.has(m[1])) {
      return `${enumClassName(m[1])}.${enumConstName(raw)}`;
    }
    if (type === 'GPUPowerPreference') return `GPUPowerPreference.${enumConstName(raw)}`;
    return JSON.stringify(raw);
  }
  throw new Error(`unmapped default ${def} for ${typeExpr} (${type})`);
}

function collectDictFields(model, dict, seen = new Set()) {
  const fields = [];
  if (dict.parent) {
    if (!model.dictionaries.has(dict.parent)) {
      // External DOM dictionary parent (e.g. EventInit): host-binding detail, excluded per ADR 0011.
      console.warn(`note: skipping external dictionary parent ${dict.parent} of ${dict.name}`);
    } else {
      fields.push(...collectDictFields(model, model.dictionaries.get(dict.parent), seen));
    }
  }
  for (const m of dict.members) {
    if (seen.has(m.name)) throw new Error(`duplicate field ${m.name} in ${dict.name}`);
    seen.add(m.name);
    fields.push({ ...m, owner: dict.name });
  }
  return fields;
}

function emitEnum(decl) {
  const name = enumClassName(decl.name);
  const lines = [];
  lines.push(`enum class ${name}(val idlName: String) {`);
  const seen = new Set();
  for (const v of decl.values) {
    const c = enumConstName(v);
    if (seen.has(c)) throw new Error(`enum const collision ${name}.${c}`);
    seen.add(c);
    lines.push(`    ${c}(${JSON.stringify(v)}),`);
  }
  if (decl.name === 'GPUFeatureName') {
    for (const f of NATIVE_EXTENSION_FEATURES) {
      const c = enumConstName(f.replace(/^wgpu-/, ''));
      if (seen.has(c)) throw new Error(`feature const collision ${c}`);
      seen.add(c);
      lines.push(`    ${c}(${JSON.stringify(f)}),`);
    }
  }
  lines.push('    ;');
  lines.push('');
  lines.push('    companion object {');
  lines.push(`        fun fromIdlName(name: String): ${name}? = entries.firstOrNull { it.idlName == name }`);
  lines.push('    }');
  lines.push('}');
  return lines.join('\n');
}

function emitNamespace(decl) {
  const lines = [`object ${decl.name} {`];
  for (const c of decl.consts) {
    let v = c.value;
    if (/^0x[0-9A-Fa-f]+$/.test(v)) {
      // keep hex
    } else if (/^\d+$/.test(v)) {
      // keep
    }
    lines.push(`    const val ${c.name}: Int = ${v}`);
  }
  lines.push('}');
  return lines.join('\n');
}


function emitWriterBody(model, fields, varName) {
  const lines = [];
  for (const f of fields) {
    const raw = f.type;
    const optionalNoDefault = !f.required && f.def == null;
    const r = resolveType(model, raw, { nullable: optionalNoDefault });
    lines.push(emitPut(model, r, `${varName}.${kname(f.name)}`, f.name, 4));
  }
  return lines.join('');
}

function putValue(model, r, expr, pad) {
  switch (r.kind) {
    case 'autoLayout':
      return `${pad}if (${expr} == null) strValue("auto") else handleValue(${expr}.handle)\n`;
    case 'string': return `${pad}strValue(${expr})\n`;
    case 'bool': return `${pad}boolValue(${expr})\n`;
    case 'int': return `${pad}i64Value(${expr}.toLong())\n`;
    case 'long': return `${pad}i64Value(${expr})\n`;
    case 'float': return `${pad}f64Value(${expr}.toDouble())\n`;
    case 'double': return `${pad}f64Value(${expr})\n`;
    case 'bytes': return `${pad}bytesValue(${expr})\n`;
    case 'unit': return `${pad}nullValue()\n`;
    case 'fn': return `${pad}nullValue()\n`;
    case 'enum': return `${pad}enumValue(${expr}.idlName)\n`;
    case 'dict': return `${pad}write${r.kt}(${expr})\n`;
    case 'iface': return `${pad}handleValue(${expr}.handle)\n`;
    case 'special': {
      const fn = SPECIAL_TYPE_EMIT[r.kt];
      if (!fn) throw new Error(`unmapped special emitter: ${r.kt}`);
      return `${pad}${fn}(this, ${expr})\n`;
    }
    case 'list': {
      const inner = r.inner;
      let elem;
      const innerPad = pad + '    ';
      if (inner.nullable) {
        elem = `${innerPad}if (it == null) nullValue() else {\n${putValue(model, { ...inner, nullable: false }, 'it', innerPad + '    ')}${innerPad}}\n`;
      } else {
        elem = putValue(model, inner, 'it', innerPad);
      }
      return `${pad}beginList(${expr}.size)\n${pad}for (it in ${expr}) {\n${elem}${pad}}\n`;
    }
    case 'map': {
      const inner = r.inner;
      const innerPad = pad + '    ';
      const valExpr = 'it.value';
      const innerExpr = inner.nullable ? 'it.value!!' : 'it.value';
      const body = inner.nullable
        ? `${innerPad}if (${valExpr} == null) nullValue() else {\n${putValue(model, { ...inner, nullable: false }, innerExpr, innerPad + '    ')}${innerPad}}\n`
        : putValue(model, inner, valExpr, innerPad);
      return `${pad}beginDict(${expr}.size)\n${pad}for (it in ${expr}) {\n${pad}    field(it.key)\n${body}${pad}}\n`;
    }
    default:
      throw new Error(`unmapped put kind: ${r.kind} (${r.kt})`);
  }
}

function emitPut(model, r, expr, key, indent) {
  const pad = ' '.repeat(indent);
  const keyCode = key != null ? `${pad}field(${JSON.stringify(key)})\n` : '';
  if (r.kind === 'autoLayout') return keyCode + putValue(model, r, expr, pad);
  if (r.nullable) {
    return `${keyCode}${pad}if (${expr} == null) nullValue() else {\n${putValue(model, { ...r, nullable: false }, expr, pad + '    ')}${pad}}\n`;
  }
  return keyCode + putValue(model, r, expr, pad);
}

function emitDescriptor(model, dict) {
  const fields = collectDictFields(model, dict);
  const params = [];
  for (const f of fields) {
    const r = resolveType(model, f.type);
    let t = `${r.kt}${r.nullable ? '?' : ''}`;
    let def;
    if (f.def != null) {
      def = defaultKotlinValue(model, f.type, f.def, { type: t, nullable: r.nullable });
    } else if (!f.required) {
      if (!t.endsWith('?')) t += '?';
      def = 'null';
    }
    params.push(`    val ${kname(f.name)}: ${t}${def != null ? ` = ${def}` : ''},`);
  }
  const klass = [];
  if (params.length === 0) {
    klass.push(`class ${dict.name}${dict.name === 'GPUBufferBinding' ? ' : GPUBindingResource' : ''}`);
  } else {
    klass.push(`data class ${dict.name}(`);
    klass.push(...params);
    klass.push(`)${dict.name === 'GPUBufferBinding' ? ' : GPUBindingResource' : ''}`);
  }
  const writer = [];
  writer.push(`internal fun IdlBinary.Writer.write${dict.name}(v: ${dict.name}) {`);
  writer.push(`    beginDict(${fields.length})`);
  writer.push(emitWriterBody(model, fields, 'v').replace(/\n$/, ''));
  writer.push('}');
  return { klass: klass.join('\n'), writer: writer.join('\n') };
}

function emitKotlinParts(model) {
  const header = `// GENERATED by tools/idlgen/index.mjs from docs/idl/webgpu.idl. DO NOT HAND-EDIT.\n// WebGPU IDL snapshot: W3C CRD 2026-11-16\n\npackage com.jlj.kmp.wgpu\n`;
  const enums = [header];
  enums.push('// ---- typedefs (numeric / union) ----');
  enums.push('typealias GPUBufferUsageFlags = Int');
  enums.push('typealias GPUMapModeFlags = Int');
  enums.push('typealias GPUTextureUsageFlags = Int');
  enums.push('typealias GPUShaderStageFlags = Int');
  enums.push('typealias GPUColorWriteFlags = Int');
  enums.push('typealias GPUBufferDynamicOffset = Int');
  enums.push('typealias GPUStencilValue = Int');
  enums.push('typealias GPUSampleMask = Int');
  enums.push('typealias GPUDepthBias = Int');
  enums.push('typealias GPUSize64 = Long');
  enums.push('typealias GPUIntegerCoordinate = Int');
  enums.push('typealias GPUIndex32 = Int');
  enums.push('typealias GPUSize32 = Int');
  enums.push('typealias GPUSignedOffset32 = Int');
  enums.push('typealias GPUSize64Out = Long');
  enums.push('typealias GPUIntegerCoordinateOut = Int');
  enums.push('typealias GPUSize32Out = Int');
  enums.push('typealias GPUFlagsConstant = Int');
  enums.push('typealias GPUPipelineConstantValue = Double');
  enums.push('typealias GPUCopyExternalImageSource = ExternalImageSource');
  enums.push('');
  for (const decl of model.order) {
    if (decl.kind === 'enum') enums.push(emitEnum(decl));
    else if (decl.kind === 'namespace') enums.push(emitNamespace(decl));
  }

  const descs = [header, '// ---- dictionaries (flattened inheritance) ----'];
  const writers = [header, '// ---- dictionary writers (TLV) ----'];
  for (const decl of model.order) {
    if (decl.kind === 'dictionary') {
      const part = emitDescriptor(model, decl);
      descs.push(part.klass);
      writers.push(part.writer);
    }
  }

  writers.push('');
  writers.push('// ---- top-level value encoder ----');
  writers.push('internal fun IdlBinary.Writer.writeIdlValue(v: Any?) {');
  writers.push('    when (v) {');
  writers.push('        null -> nullValue()');
  for (const decl of model.order) {
    if (decl.kind === 'dictionary') writers.push(`        is ${decl.name} -> write${decl.name}(v)`);
  }
  writers.push('        is GPUColor -> writeGPUColor(this, v)');
  writers.push('        is GPUOrigin2D -> writeGPUOrigin2D(this, v)');
  writers.push('        is GPUOrigin3D -> writeGPUOrigin3D(this, v)');
  writers.push('        is GPUExtent3D -> writeGPUExtent3D(this, v)');
  writers.push('        is CanvasToneMapping -> writeCanvasToneMapping(this, v)');
  writers.push('        is String -> strValue(v)');
  writers.push('        is Boolean -> boolValue(v)');
  writers.push('        is Int -> i64Value(v.toLong())');
  writers.push('        is Long -> i64Value(v)');
  writers.push('        is Float -> f64Value(v.toDouble())');
  writers.push('        is Double -> f64Value(v)');
  writers.push('        is ByteArray -> bytesValue(v)');
  writers.push('        else -> error("unsupported IDL value ${v::class.simpleName}")');
  writers.push('    }');
  writers.push('}');
  writers.push('');
  writers.push('internal fun encodeIdlValue(v: Any?): ByteArray =');
  writers.push('    IdlBinary.Writer().also { it.writeIdlValue(v) }.toByteArray()');

  return {
    'GpuEnums.kt': enums.join('\n\n') + '\n',
    'GpuDescriptors.kt': descs.join('\n\n') + '\n',
    'GpuDescriptorWriters.kt': writers.join('\n\n') + '\n',
  };
}

function escapeMd(s) {
  return String(s).replace(/\|/g, '\\|').replace(/\n/g, ' ');
}

function emitApiReference(model, manifest) {
  const lines = [];
  lines.push('# kmp-wgpu 0.9 API reference (WebGPU IDL)');
  lines.push('');
  lines.push('> GENERATED by `tools/idlgen/index.mjs` from `docs/idl/webgpu.idl` (W3C CRD 2026-11-16). DO NOT HAND-EDIT.');
  lines.push('> Package: `com.jlj.kmp.wgpu`. Async (WebGPU Promise) operations are Kotlin `suspend`; the reference lists the IDL signature.');
  lines.push('> Non-IDL additions (`GpuExtensions.kt`, samples, surface sugars) are listed at the end.');
  lines.push('');
  lines.push('## Objects (interfaces & mixins)');
  lines.push('');
  const allInterfaces = [...model.order].filter((d) => d.kind === 'interface' || d.kind === 'mixin');
  for (const decl of allInterfaces) {
    lines.push(`### ${decl.name}${decl.parent ? ` : ${decl.parent}` : ''}${decl.kind === 'mixin' ? ' (mixin)' : ''}`);
    lines.push('');
    const manifestIface = manifest?.interfaces?.[decl.name];
    const allMembers = [...decl.members, ...((model.partials.get(decl.name)) || [])];
    if (allMembers.length === 0) {
      lines.push('_no members_');
      lines.push('');
      continue;
    }
    lines.push('| Member | Kind | IDL signature | Kotlin | Status |');
    lines.push('|---|---|---|---|---|');
    for (const m of allMembers) {
      if (m.kind === 'setlike') {
        const st = manifestIface?.members?.['entries']?.status || manifestIface?.members?.['size']?.status || '—';
        lines.push(`| setlike | ${m.type} | readonly setlike<${escapeMd(m.type)}> | Set<${escapeMd(m.type)}> | ${st} |`);
        continue;
      }
      if (m.kind === 'constructor') {
        const ps = m.params.map((p) => `${p.name}: ${p.type}`).join(', ');
        lines.push(`| constructor | constructor | (${escapeMd(ps)}) | object created by runtime | — |`);
        continue;
      }
      const st = manifestIface?.members?.[m.name]?.status || '—';
      const ktType = (() => {
        try {
          if (m.kind === 'attribute') {
            const r = resolveType(model, m.type);
            return `${r.kt}${r.nullable ? '?' : ''}`;
          }
          const r = resolveType(model, m.returnType);
          return `${r.kt}${r.nullable ? '?' : ''}`;
        } catch { return '—'; }
      })();
      if (m.kind === 'attribute') {
        const sig = `${m.static ? 'static ' : ''}${m.readonly ? 'readonly ' : ''}attribute ${m.type} ${m.name}`;
        lines.push(`| ${escapeMd(m.name)} | attribute | ${escapeMd(sig)} | ${escapeMd(ktType)} | ${st} |`);
      } else {
        const ps = m.params.map((p) => `${p.optional ? 'optional ' : ''}${p.type} ${p.name}`).join(', ');
        const sig = `${m.static ? 'static ' : ''}${m.returnType} ${m.name}(${ps})`;
        const promise = /^Promise</.test(m.returnType) ? ' (suspend)' : '';
        lines.push(`| ${escapeMd(m.name)} | operation | ${escapeMd(sig)} | ${escapeMd(ktType)}${promise} | ${st} |`);
      }
    }
    lines.push('');
  }
  lines.push('## Dictionaries (descriptor data classes)');
  lines.push('');
  for (const decl of model.order.filter((d) => d.kind === 'dictionary')) {
    const fields = collectDictFields(model, decl);
    lines.push(`### ${decl.name}${decl.parent ? ` : ${decl.parent}` : ''}`);
    lines.push('');
    lines.push('| Field | Required | Default | IDL type |');
    lines.push('|---|---|---|---|');
    for (const f of fields) {
      lines.push(`| ${escapeMd(f.name)} | ${f.required ? 'yes' : 'no'} | ${f.def != null ? escapeMd(f.def) : '—'} | ${escapeMd(f.type)} |`);
    }
    lines.push('');
  }
  lines.push('## Enums');
  lines.push('');
  for (const decl of model.order.filter((d) => d.kind === 'enum')) {
    lines.push(`- \`${decl.name}\`: ${decl.values.map((v) => `\`${v}\``).join(', ')}`);
  }
  lines.push('');
  lines.push('## Namespaces (bit flag constants)');
  lines.push('');
  for (const decl of model.order.filter((d) => d.kind === 'namespace')) {
    lines.push(`- \`object ${decl.name}\`: ${decl.consts.map((c) => `\`${c.name}\``).join(', ')}`);
  }
  lines.push('');
  lines.push('## Non-IDL additions (hand-written, see source)');
  lines.push('');
  lines.push('- `GpuExtensions.kt`: `textureCopyBytesPerRow(width, bytesPerPixel = 4)`, `GPUDevice.timestampPeriodNs`, `GPU.isAvailable()`, `GPU.blockedMessage()`.');
  lines.push('- `GpuException`: public exception type for runtime failures; messages include operation + object/field + how to fix.');
  lines.push('- Async: only Kotlin `suspend` for WebGPU Promise operations; `GPUBuffer.mapAsync(...)` returns `Unit`, read data via `getMappedRange(...)` (returns a copy).');
  lines.push('- Command recording: `GPUCommandEncoder` records commands in Kotlin and submits the whole frame in one batch on `finish()`.');
  lines.push('- Surface module (`kmp-wgpu-surface`, package `com.jlj.kmp.wgpu.surface`): `AndroidSurfaces` / `IosSurfaces` / `OhosSurfaces` / `JsSurfaces` (`createCanvasContext`, `suspend createFullscreenPass`, `suspend createModelPass`, `lastCreateError`) + sugars `ComputeReadback` / `FullscreenPass` / `ModelPass`.');
  lines.push('- Samples: `com.jlj.kmp.wgpu.samples.*` (9 capability groups, compiled and self-checked by `tools/check.sh`).');
  return lines.join('\n') + '\n';
}

// ---------------------------------------------------------------- ledger

const MANIFEST_PATH = path.join(import.meta.dirname, 'coverage-manifest.json');
function initManifest(model) {
  const out = { interfaces: {}, notes: {} };
  for (const decl of model.order) {
    if (!['interface', 'mixin'].includes(decl.kind)) continue;
    const members = {};
    for (const m of [...decl.members, ...((model.partials.get(decl.name)) || [])]) {
      if (m.kind === 'operation' || m.kind === 'attribute' || m.kind === 'setlike') {
        members[m.name] = { status: '⏳', note: '0.9 实现中' };
      }
    }
    for (const inc of model.includes) {
      if (inc.target === decl.name && model.mixins.has(inc.mixin)) {
        for (const m of model.mixins.get(inc.mixin).members) {
          if (m.kind === 'operation' || m.kind === 'attribute' || m.kind === 'setlike') {
            members[m.name] = members[m.name] || { status: '⏳', note: '0.9 实现中' };
          }
        }
      }
    }
    out.interfaces[decl.name] = { note: '', members };
  }
  return out;
}

function emitLedger(model) {
  let manifest = { interfaces: {}, notes: {} };
  if (process.argv.includes('--init-manifest')) {
    manifest = initManifest(model);
    fs.writeFileSync(MANIFEST_PATH, JSON.stringify(manifest, null, 2) + '\n');
    console.log('wrote coverage-manifest.json template');
  } else if (fs.existsSync(MANIFEST_PATH)) manifest = JSON.parse(fs.readFileSync(MANIFEST_PATH, 'utf8'));
  const exposed = new Set(Object.keys(manifest.interfaces || {}));
  const lines = [];
  lines.push('# WebGPU IDL 覆盖率账本（0.9）');
  lines.push('');
  lines.push('- **口径**：WebGPU 1.0 核心 IDL 全量公开接口与成员（排除 DOM/Canvas 宿主绑定细节）；生成器自检：任何 IDL 成员缺登记即构建失败。');
  lines.push('- 快照：`docs/idl/webgpu.idl`（W3C CRD 2026-11-16，见 `docs/idl/README.md`）。');
  lines.push('- ✅ API 可用 · ⚠️ API 存在但该端/该能力按 WebGPU 语义诚实失败（见备注）');
  lines.push('');
  const hostBindings = new Set(['NavigatorGPU', 'GPUObjectBase', 'GPUCommandsMixin']);
  const missing = [];
  for (const decl of model.order) {
    if (!['interface', 'mixin'].includes(decl.kind)) continue;
    if (hostBindings.has(decl.name)) continue;
    const members = [...decl.members, ...((model.partials.get(decl.name)) || [])];
    const entry = (manifest.interfaces || {})[decl.name];
    if (!entry) missing.push(`interface ${decl.name}`);
    lines.push(`## ${decl.name}`);
    if (entry && entry.note) lines.push(`> ${entry.note}`);
    lines.push('');
    const ops = members.filter((m) => m.kind === 'operation' || m.kind === 'attribute' || m.kind === 'setlike');
    // include inherited mixin members
    const extra = [];
    for (const inc of model.includes) {
      if (inc.target === decl.name && model.mixins.has(inc.mixin)) {
        extra.push(...model.mixins.get(inc.mixin).members);
      }
    }
    const all = [...ops, ...extra];
    if (all.length === 0) {
      lines.push('| 成员 | 状态 | 备注 |');
      lines.push('|---|---|---|');
      lines.push(`| （无成员对象） | ✅ | 句柄类型 |`);
    } else {
      lines.push('| 成员 | 状态 | 备注 |');
      lines.push('|---|---|---|');
      for (const m of all) {
        const sig = m.kind === 'operation'
          ? `${m.name}(${m.params.map((p) => `${p.type} ${p.name}`).join(', ')})`
          : m.kind === 'attribute' ? `attribute ${m.name}: ${m.type}` : `setlike<${m.type}>`;
        const impl = manifest.interfaces?.[decl.name]?.members?.[m.name];
        if (!impl) missing.push(`${decl.name}.${m.name}`);
        const status = impl?.status || '⚠️';
        lines.push(`| \`${sig.replace(/\|/g, '\\|')}\` | ${status} | ${impl?.note || ''} |`);
      }
    }
    lines.push('');
  }
  if (missing.length) {
    console.error(`ERROR ledger manifest missing ${missing.length} entries: ${missing.slice(0, 8).join(', ')}...`);
    process.exitCode = 1;
  }
  return { markdown: lines.join('\n') + '\n', missing };
}

// ---------------------------------------------------------------- main

function main() {
  const model = parseIDL(fs.readFileSync(IDL_PATH, 'utf8'));
  console.log(`parsed: ${model.interfaces.size} interfaces, ${model.mixins.size} mixins, ${model.dictionaries.size} dictionaries, ${model.enums.size} enums, ${model.namespaces.size} namespaces, ${model.typedefs.size} typedefs`);
  const parts = emitKotlinParts(model);
  fs.mkdirSync(OUT_DIR, { recursive: true });
  for (const [name, content] of Object.entries(parts)) {
    fs.writeFileSync(path.join(OUT_DIR, name), content);
    console.log(`wrote ${path.relative(ROOT, path.join(OUT_DIR, name))} (${content.length} bytes)`);
  }

  const { markdown, missing } = emitLedger(model);
  fs.writeFileSync(LEDGER_PATH, markdown);
  console.log(`wrote ${path.relative(ROOT, LEDGER_PATH)}${missing.length ? ` (missing manifest entries: ${missing.length})` : ''}`);

  const manifest = fs.existsSync(MANIFEST_PATH) ? JSON.parse(fs.readFileSync(MANIFEST_PATH, 'utf8')) : null;
  fs.writeFileSync(API_REF_PATH, emitApiReference(model, manifest));
  console.log(`wrote ${path.relative(ROOT, API_REF_PATH)}`);
}

main();
