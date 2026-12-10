# Chapter 11: the ceremony

- `byhand.py`: every number the chapter works by hand (Asha's, Ben's and
  Chen's steps on chapter 8's 67-hour curve and their pairing checks, the
  mixed check, the 2^28 hashing behind snarkjs's 26 minutes, the .ptau
  file sizes), recomputed by python3 (standard library only). Optional
  for the reader.
- `interop.sh`: snarkjs makes a three-person ceremony and checks it; mum
  reads it (`mum ptau show`, `mum ptau check`); then Groth16 keys for the
  4-by-4 Sudoku both ways: mum's phase 2 and proof, which snarkjs accepts,
  and snarkjs's phase 2 and proof, which mum accepts. mum reads .ptau
  files and does not write them.
- `wrong4.txt`: a 4-by-4 puzzle with no solution, for the forger.
- `answers/`: answers to "Your turn" (try them first): `README.md` works
  every exercise; `mine.rs` holds the Rust answers, which
  `mum/tests/ch11_yourturn.rs` checks.
- `run.sh`: for verifiers; reruns everything into `results/raw/ch11-*.txt`,
  including the referee's tests against arkworks
  (`code/referee/tests/ch11_ceremony.rs`), and checks the book's numbers.

The reader runs the chapter from the `code` folder:

    cargo run -q --release -- ceremony hand
    cargo run -q --release -- ceremony run --out lab/out/ch11
    sh ch11-ceremony/interop.sh
    cargo run -q --release -- ptau check lab/ptau/powersOfTau28_hez_final_08.ptau
    cargo run -q --release -- ptau show lab/ptau/powersOfTau28_hez_final_08.ptau
    cargo run -q --release --example ch11_yourturn

`ceremony run --from FILE.ptau` takes phase 1 from a .ptau file (the
Hermez file, or the one `interop.sh` makes) instead of three people of
its own. The ceremony is `mum/src/ceremony.rs`; the file reader is
`mum/src/ptau.rs`. The people's numbers in these runs are seeded so the
book's numbers repeat, which means they are no secret: never use these
keys for anything real.

## Inside a .ptau file

Chapter 11, section 11.10, runs `mum ptau show` on the Hermez 2^8 file.
Here are the details the chapter leaves out. `byhand.py` (lines marked
`§11.10`) works out every size below from the section layout, and each
equals the file's.

**The sizes.** Section 2 holds 2 × 256 − 1 = 511 G1 points of 64 bytes:
32,704 bytes. Section 3, 256 G2 points of 128 bytes: 32,768. Sections 4
and 5, 256 G1 points each: 16,384. Section 6, one G2 point: 128. Sections
12 to 15 are the "prepared" part: the same powers converted, once, into
the per-row form a circuit's phase 2 needs, for every circuit size up to
2^8. snarkjs's `prepare phase2` makes them, and mum ignores them, since it
does its own conversion (the box in section 11.5). Together they are
196,288 bytes, more than half the file.

**How a number is written.** The first G1 point is BN254's starting
point (1, 2), yet its x is stored as the bytes 9d 0d 8f c5 ... The bytes
are little-endian, least significant byte first, where chapter 7's
EIP-196 points were the other way round. And each number is stored
multiplied by 2^256 on the p-hour clock, a form that makes snarkjs's own
multiplications faster. mum reads the first point back by multiplying by
one over 2^256: x = 1.

**A contribution record** is 1,504 bytes plus a name. Its parts, from the
file's own layout:

| part | bytes | what it is for |
|---|---|---|
| [s]G1, [s]G2, [alpha]G1, [beta]G1, [beta]G2 after this step | 64 + 128 + 64 + 64 + 128 = 448 | where the chain stood after this person |
| the key: g1_s and g1_sx for s, alpha and beta, and three G2 points | 6 × 64 + 3 × 128 = 768 | the number hidden, for check 1 and for the proof that the person knew it |
| a hash state, and the next hash | 216 + 64 = 280 | the hash chain snarkjs retraces |
| type (person or beacon) and the length of what follows | 4 + 4 = 8 | |
| the name, or the beacon's details | 1 + 1 + 6 for "weijie" | |

That adds up: weijie's record is 1,504 + 8 = 1,512 bytes, and the
beacon's, with no name but its 2^10 rounds and its 32-byte value,
1,504 + 36 = 1,540.

**The file sizes** from 2^8 to 2^12, all with the same 55 records:

| file | rows | bytes | without sections 12 to 15 |
|---|---|---|---|
| `powersOfTau28_hez_final_08.ptau` | 256 | 378,008 | 181,672 |
| `powersOfTau28_hez_final_09.ptau` | 512 | 672,920 | 279,976 |
| `powersOfTau28_hez_final_10.ptau` | 1,024 | 1,262,744 | 476,584 |
| `powersOfTau28_hez_final_11.ptau` | 2,048 | 2,442,392 | 869,800 |
| `powersOfTau28_hez_final_12.ptau` | 4,096 | 4,801,688 | 1,656,232 |

Each doubling of the rows roughly doubles the file, since every list
doubles; only the records stay at 83,164 bytes.
