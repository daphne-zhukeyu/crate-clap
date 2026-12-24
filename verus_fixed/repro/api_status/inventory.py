"""List every public function of a crate from rustdoc JSON: free fns, inherent methods,
trait-impl methods (for local traits or local types), and trait (provided/required) methods.
Output: TSV  path<TAB>kind<TAB>impl<TAB>name<TAB>file:line"""
import json, sys
d = json.load(open(sys.argv[1]))
idx = d['index']; paths = d['paths']
def name_of_type(t):
    if t is None: return '?'
    if 'resolved_path' in t:
        p = t['resolved_path']; return p.get('path') or p.get('name')
    if 'primitive' in t: return t['primitive']
    if 'generic' in t: return t['generic']
    if 'borrowed_ref' in t: return '&' + name_of_type(t['borrowed_ref']['type'])
    if 'tuple' in t: return '(' + ','.join(name_of_type(x) for x in t['tuple']) + ')'
    if 'slice' in t: return '[' + name_of_type(t['slice']) + ']'
    return str(list(t.keys())[0])
rows = []
crate_id = 0
# walk modules from the root, following public items (re-exports included)
seen = set()
def walk(mid, path):
    if mid in seen: return
    seen.add(mid)
    it = idx[str(mid)] if str(mid) in idx else None
    if it is None: return
    inner = it['inner']
    if 'module' in inner:
        for c in inner['module']['items']:
            ci = idx.get(str(c))
            if ci is None: continue
            if 'use' in ci['inner']:
                u = ci['inner']['use']
                if u.get('id') is not None and str(u['id']) in idx:
                    tgt = idx[str(u['id'])]
                    walk(u['id'], path + [u['name']] if 'module' in tgt['inner'] else path)
                    if 'module' not in tgt['inner']:
                        visit_item(u['id'], path, u['name'])
                continue
            if ci.get('visibility') != 'public': continue
            if 'module' in ci['inner']:
                walk(c, path + [ci['name']])
            else:
                visit_item(c, path, ci['name'])
def loc(it):
    s = it.get('span')
    return f"{s['filename']}:{s['begin'][0]}" if s else '?'
done_items = set()
def visit_item(iid, path, name):
    key = (iid,)
    if key in done_items: return
    done_items.add(key)
    it = idx.get(str(iid))
    if it is None: return
    inner = it['inner']
    p = '::'.join(path + [name])
    if 'function' in inner:
        rows.append((p, 'fn', '', name, loc(it)))
    for k in ('struct', 'enum', 'union'):
        if k in inner:
            for imp in inner[k]['impls']:
                visit_impl(imp, p)
    if 'trait' in inner:
        for m in inner['trait']['items']:
            mi = idx.get(str(m))
            if mi and 'function' in mi['inner']:
                has_body = mi['inner']['function'].get('has_body')
                rows.append((p, 'trait-method' + (' (provided)' if has_body else ' (required)'), f'trait {name}', mi['name'], loc(mi)))
        for imp in inner['trait']['implementations']:
            visit_impl(imp, None)
impl_seen = set()
def visit_impl(imp, owner):
    if imp in impl_seen: return
    impl_seen.add(imp)
    ii = idx.get(str(imp))
    if ii is None: return
    im = ii['inner']['impl']
    if im.get('is_synthetic') or im.get('blanket_impl') is not None: return
    tr = im.get('trait')
    tname = (tr.get('path') or tr.get('name')) if tr else None
    if ii.get('crate_id', 0) != 0: return
    for_t = name_of_type(im['for'])
    for m in im['items']:
        mi = idx.get(str(m))
        if mi is None or 'function' not in mi['inner']: continue
        if tr is None and mi.get('visibility') != 'public': continue
        hdr = f"impl {tname} for {for_t}" if tname else f"impl {for_t}"
        rows.append((owner or for_t, 'trait-impl-method' if tname else 'method', hdr, mi['name'], loc(mi)))
walk(d['root'], [])
for r in sorted(set(rows), key=lambda r: (r[4].split(':')[0], int(r[4].split(':')[1]) if r[4] != '?' else 0)):
    print('\t'.join(r))
