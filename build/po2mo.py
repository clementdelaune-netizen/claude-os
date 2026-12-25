#!/usr/bin/env python3
"""Convertit un .po simple (msgid/msgstr sur une ligne) en .mo. Usage : po2mo.py fichier.po sortie.mo"""
import ast, struct, sys
cat, k = {}, None
for line in open(sys.argv[1], encoding="utf-8"):
    line = line.strip()
    if line.startswith("msgid "): k = ast.literal_eval(line[6:])
    elif line.startswith("msgstr ") and k is not None: cat[k] = ast.literal_eval(line[7:]); k = None
keys = sorted(cat)
ids = b"".join(x.encode() + b"\0" for x in keys); strs = b"".join(cat[x].encode() + b"\0" for x in keys)
n = len(keys); o1 = 28; o2 = o1 + 8 * n; base = o2 + 8 * n
ti, ts, p = [], [], 0
for x in keys: b = x.encode(); ti.append((len(b), base + p)); p += len(b) + 1
base2 = base + len(ids); p = 0
for x in keys: b = cat[x].encode(); ts.append((len(b), base2 + p)); p += len(b) + 1
out = struct.pack("<7I", 0x950412de, 0, n, o1, o2, 0, 0)
out += b"".join(struct.pack("<2I", *t) for t in ti) + b"".join(struct.pack("<2I", *t) for t in ts) + ids + strs
open(sys.argv[2], "wb").write(out)
