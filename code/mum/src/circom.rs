//! Reading circom's output files, so mum can compare its circuit with
//! circom's: the `.r1cs` file (the rows), the `.wtns` file (the wire
//! values) and the `.sym` file (each wire's name). The formats are
//! iden3's, described in the r1csfile repository (r1cs_bin_format.md);
//! numbers are little-endian, field numbers 32 bytes each.
//! circom is GPL-3.0: mum only reads the files it writes.

use crate::clock::Clock;
use crate::r1cs::{R1cs, Row, Sum};
use std::collections::HashMap;
use veil::bignum::Big;

/// A byte reader that says where it ran out, instead of panicking.
struct Bytes<'a> {
    data: &'a [u8],
    at: usize,
    file: &'a str,
}

impl<'a> Bytes<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8], String> {
        let end = self.at.checked_add(n).filter(|&e| e <= self.data.len());
        let end =
            end.ok_or(format!("{}: cut short at byte {}", self.file, self.at))?;
        let s = &self.data[self.at..end];
        self.at = end;
        Ok(s)
    }

    fn u32(&mut self) -> Result<u32, String> {
        let b = self.take(4)?;
        Ok(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }

    fn u64(&mut self) -> Result<u64, String> {
        let lo = self.u32()? as u64;
        Ok(lo | (self.u32()? as u64) << 32)
    }

    /// A field number: n8 bytes, lowest first.
    fn number(&mut self, n8: usize) -> Result<Big, String> {
        let mut b = self.take(n8)?.to_vec();
        b.reverse();
        Ok(Big::from_be_bytes(&b))
    }

    /// The magic word and version, then each section's type and bytes.
    fn sections(
        &mut self,
        magic: &[u8],
    ) -> Result<HashMap<u32, &'a [u8]>, String> {
        if self.take(4)? != magic {
            return Err(format!(
                "{}: not a {} file",
                self.file,
                String::from_utf8_lossy(magic)
            ));
        }
        let _version = self.u32()?;
        let mut out = HashMap::new();
        for _ in 0..self.u32()? {
            let kind = self.u32()?;
            let size = self.u64()? as usize;
            out.insert(kind, self.take(size)?);
        }
        Ok(out)
    }
}

fn section<'a>(
    s: &HashMap<u32, &'a [u8]>,
    kind: u32,
    file: &'a str,
) -> Result<Bytes<'a>, String> {
    let data = s.get(&kind).ok_or(format!("{file}: no section {kind}"))?;
    Ok(Bytes { data, at: 0, file })
}

/// What circom's `.r1cs` file says about the circuit.
pub struct CircomR1cs {
    pub prime: Big,
    pub wires: usize,
    pub public_outputs: usize,
    pub public_inputs: usize,
    pub private_inputs: usize,
    pub r1cs: R1cs,
}

/// Read a `.r1cs` file: the header (section 1) and the rows (section 2),
/// each row three sums of (wire, weight) pairs, meaning A * B - C = 0.
pub fn read_r1cs(data: &[u8], file: &str) -> Result<CircomR1cs, String> {
    let mut f = Bytes { data, at: 0, file };
    let s = f.sections(b"r1cs")?;
    let mut h = section(&s, 1, file)?;
    let n8 = h.u32()? as usize;
    let prime = h.number(n8)?;
    let wires = h.u32()? as usize;
    let (outs, ins, prv) =
        (h.u32()? as usize, h.u32()? as usize, h.u32()? as usize);
    let _labels = h.u64()?;
    let m = h.u32()?;
    let mut c = section(&s, 2, file)?;
    let read_sum = |c: &mut Bytes| -> Result<Sum, String> {
        let mut sum = Sum::default();
        for _ in 0..c.u32()? {
            let w = c.u32()? as usize;
            if w >= wires {
                return Err(format!("{file}: wire {w} out of range"));
            }
            sum.0.push((w, c.number(n8)?));
        }
        Ok(sum)
    };
    let mut rows = Vec::new();
    for i in 0..m {
        let (a, b, cc) =
            (read_sum(&mut c)?, read_sum(&mut c)?, read_sum(&mut c)?);
        rows.push(Row {
            a,
            b,
            c: cc,
            what: format!("circom's row {}", i + 1),
        });
    }
    let names = (0..wires).map(|w| format!("wire {w}")).collect();
    Ok(CircomR1cs {
        prime: prime.clone(),
        wires,
        public_outputs: outs,
        public_inputs: ins,
        private_inputs: prv,
        r1cs: R1cs {
            clock: Clock::new(prime),
            names,
            public: outs + ins,
            rows,
        },
    })
}

/// Read a `.wtns` file: the prime, then one number per wire.
pub fn read_wtns(data: &[u8], file: &str) -> Result<(Big, Vec<Big>), String> {
    let mut f = Bytes { data, at: 0, file };
    let s = f.sections(b"wtns")?;
    let mut h = section(&s, 1, file)?;
    let n8 = h.u32()? as usize;
    let prime = h.number(n8)?;
    let count = h.u32()? as usize;
    let mut v = section(&s, 2, file)?;
    let values = (0..count).map(|_| v.number(n8)).collect::<Result<_, _>>()?;
    Ok((prime, values))
}

/// Read a `.sym` file: lines "label,wire,component,name". Returns each
/// signal's name (without circom's "main." in front) and its wire, for
/// the signals that kept a wire (circom writes -1 for the others).
pub fn read_sym(text: &str) -> Result<HashMap<String, usize>, String> {
    let mut out = HashMap::new();
    for (i, line) in text.lines().enumerate() {
        let f: Vec<&str> = line.split(',').collect();
        if f.len() != 4 {
            return Err(format!("line {}: expected 4 fields", i + 1));
        }
        if let Ok(w) = f[1].parse::<usize>() {
            let name = f[3].strip_prefix("main.").unwrap_or(f[3]);
            out.insert(name.to_string(), w);
        }
    }
    Ok(out)
}
