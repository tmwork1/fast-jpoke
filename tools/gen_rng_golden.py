"""fj-core の RNG / tuple hash 単体テスト用ゴールデン値を CPython から生成する。

使い方: python tools/gen_rng_golden.py  (CPython 3.11, 64bit)
出力: crates/fj-core/src/rng_golden.rs, crates/fj-core/src/pyhash_golden.rs
"""
import struct
import sys
from pathlib import Path
from random import Random

assert sys.version_info[:2] == (3, 11), sys.version
assert sys.hash_info.width == 64

ROOT = Path(__file__).resolve().parent.parent / "crates" / "fj-core" / "src"


def fbits(x: float) -> int:
    return struct.unpack("<Q", struct.pack("<d", x))[0]


def rng_golden() -> str:
    out = ["// 自動生成: tools/gen_rng_golden.py (編集禁止)"]
    r = Random(0)
    out.append(f"const GOLD_GENRAND_SEED0: [u32; 5] = {[r.getrandbits(32) for _ in range(5)]};")
    r = Random(12345)
    vals = ", ".join(f"0x{fbits(r.random()):016x}" for _ in range(5))
    out.append(f"const GOLD_RANDOM_12345: &[u64] = &[{vals}];")
    seeds = [0, 1, -1, 2**32 - 1, 2**32, -(2**40 + 3), 2**64 + 5, 2**100 + 12345, 0x9E3779B9]
    items = ", ".join(f"({s}, {Random(s).getrandbits(32)})" for s in seeds)
    out.append(f"const GOLD_SEED_VARIANTS: &[(i128, u32)] = &[{items}];")
    r = Random(42)
    ks = [1, 5, 31, 32, 33, 48, 63, 64, 0, 7]
    items = ", ".join(f"({k}, {r.getrandbits(k)})" for k in ks)
    out.append(f"const GOLD_GETRANDBITS_42: &[(u32, u64)] = &[{items}];")
    r = Random(7)
    ints = [r.randint(2, 5) for _ in range(5)] + [r.randint(0, 1) for _ in range(3)]
    ints += [r.randrange(10, 20, 3) for _ in range(3)] + [r.choice(range(6)) for _ in range(3)]
    out.append(f"const GOLD_INTS_7: &[i64] = &{ints};")
    r = Random(99)
    v = list(range(10))
    r.shuffle(v)
    out.append(f"const GOLD_SHUFFLE_99: [usize; 10] = {v};")
    out.append(f"const GOLD_SAMPLE6_99: [usize; 3] = {r.sample(range(6), 3)};")
    out.append(f"const GOLD_SAMPLE100_99: [usize; 8] = {r.sample(range(100), 8)};")
    r = Random(5)
    out.append(f"const GOLD_UNIFORM_5: u64 = 0x{fbits(r.uniform(0.85, 1.0)):016x};")
    return "\n".join(out) + "\n"


def hash_golden() -> str:
    out = ["// 自動生成: tools/gen_rng_golden.py (編集禁止)"]
    ints = [0, 1, -1, -2, 2**61 - 1, 2**61, 2**61 - 2, -(2**61), 2**63 - 1, -(2**63), 2**64 + 7, 12345678901234567890123]
    items = ", ".join(f"({i}, {hash(i)})" for i in ints)
    out.append(f"const GOLD_INT_HASH: &[(i128, i64)] = &[{items}];")
    pairs = [(0, 0), (0, 1), (1, 0), (42, 1), (12345, 3), (2**32 - 1, 7), (-1, 0), (2**61 - 1, 2)]
    items = ", ".join(f"({a}, {b}, {hash((a, b))})" for a, b in pairs)
    out.append(f"const GOLD_PAIR_HASH: &[(i128, i128, i64)] = &[{items}];")
    tups = [(), (5,), (1, 2, 3)]
    items = ", ".join("(&[" + ", ".join(str(x) for x in t) + f"], {hash(t)})" for t in tups)
    out.append(f"const GOLD_TUPLE_HASH: &[(&[i128], i64)] = &[{items}];")
    # jpoke の reseed: hash((seed, n)) & 0xFFFFFFFF
    items = ", ".join(f"({s}, {n}, {hash((s, n)) & 0xFFFFFFFF})" for s in (0, 1, 777, 2**32 - 1) for n in (1, 2, 3))
    out.append(f"const GOLD_RESEED: &[(u32, u32, u32)] = &[{items}];")
    return "\n".join(out) + "\n"


(ROOT / "rng_golden.rs").write_text(rng_golden(), encoding="utf-8")
(ROOT / "pyhash_golden.rs").write_text(hash_golden(), encoding="utf-8")
print("ok")
