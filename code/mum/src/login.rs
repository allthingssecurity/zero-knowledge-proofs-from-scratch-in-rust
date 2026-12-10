//! A login where the password never leaves the device. The client turns
//! the password into a secret number x and registers only y = g^x; at each
//! login it sends a Schnorr proof, made one message by Fiat-Shamir, bound
//! to the user name and to a fresh session number from the server.

use crate::clock::Setting;
use crate::schnorr::{self, About, Hashing, Proof};
use crate::seeded::Seeded;
use std::collections::HashMap;
use veil::bignum::Big;
use veil::sha256::Sha256;

/// x from the password: SHA-256 of a label, the user name and the
/// password, read as a number. A real system would use a deliberately slow
/// recipe here, because y lets anyone who holds it test guesses (section
/// 3.9); SHA-256 keeps the chapter short.
pub fn secret_from_password(set: &Setting, user: &str, password: &str) -> Big {
    let mut h = Sha256::new();
    for part in [
        b"mum login x".as_slice(),
        user.as_bytes(),
        password.as_bytes(),
    ] {
        h.update(&(part.len() as u32).to_be_bytes());
        h.update(part);
    }
    set.steps.hour(&Big::from_be_bytes(&h.finish()))
}

/// The client's side of a login: x from the password, a fresh nonce r,
/// and the proof's bytes. Only the bytes leave the device.
pub fn client_proof(
    set: &Setting,
    user: &str,
    password: &str,
    session: &[u8],
    r: &Big,
) -> Vec<u8> {
    let x = secret_from_password(set, user, password);
    let y = set.g_to(&x);
    let about = About {
        y: &y,
        who: user.as_bytes(),
        context: session,
    };
    schnorr::prove(set, &x, r, &about).to_bytes(set)
}

/// The server keeps y for each user, the session numbers it has handed
/// out and not yet seen used, and a log of every message it receives.
pub struct Server {
    pub set: Setting,
    users: HashMap<String, Big>,
    open: Vec<(String, Vec<u8>)>,
    pub log: Vec<String>,
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

impl Server {
    pub fn new(set: Setting) -> Server {
        Server {
            set,
            users: HashMap::new(),
            open: Vec::new(),
            log: Vec::new(),
        }
    }

    /// Registration: the client sends its user name and y, nothing else.
    pub fn register(&mut self, user: &str, y: &[u8]) -> Result<(), String> {
        self.log.push(format!("register user={user} y={}", hex(y)));
        let y = Big::from_be_bytes(y);
        if !self.set.on_walk(&y) {
            return Err("y is not on g's walk".into());
        }
        self.users.insert(user.to_string(), y);
        Ok(())
    }

    /// Step 1 of a login: a fresh 32-byte session number for this user.
    /// Seeded here so the book's runs repeat; a real server draws it from
    /// the operating system.
    pub fn start(&mut self, user: &str, coins: &mut Seeded) -> Vec<u8> {
        let session: Vec<u8> = (0..4)
            .flat_map(|_| coins.next_u64().to_be_bytes())
            .collect();
        self.log
            .push(format!("start user={user} session={}", hex(&session)));
        self.open.push((user.to_string(), session.clone()));
        session
    }

    /// Step 2: the proof. A session number counts once, whatever happens.
    pub fn finish(&mut self, user: &str, session: &[u8], proof: &[u8]) -> bool {
        let at = self
            .open
            .iter()
            .position(|(u, s)| u == user && s == session);
        let fresh = at.map(|i| self.open.remove(i)).is_some();
        let ok = fresh
            && match (self.users.get(user), Proof::from_bytes(&self.set, proof))
            {
                (Some(y), Some(p)) => {
                    let about = About {
                        y,
                        who: user.as_bytes(),
                        context: session,
                    };
                    schnorr::verify(&self.set, Hashing::Everything, &p, &about)
                }
                _ => false,
            };
        let verdict = if ok { "accepted" } else { "rejected" };
        self.log.push(format!(
            "finish user={user} session={} proof={} {verdict}",
            hex(session),
            hex(proof)
        ));
        ok
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn right_password_in_wrong_password_and_replay_out() {
        let set = Setting::ffdhe2048();
        let mut server = Server::new(set.clone());
        let mut coins = Seeded::new(3);
        let x = secret_from_password(&set, "peggy", "open sesame");
        server
            .register("peggy", &set.hour_bytes(&set.g_to(&x)))
            .unwrap();
        let session = server.start("peggy", &mut coins);
        let r = schnorr::seeded_nonce(&set, &mut coins);
        let p = client_proof(&set, "peggy", "open sesame", &session, &r);
        assert!(server.finish("peggy", &session, &p));
        // the same proof again, on the same or a new session: no
        assert!(!server.finish("peggy", &session, &p));
        let new = server.start("peggy", &mut coins);
        assert!(!server.finish("peggy", &new, &p));
        let new = server.start("peggy", &mut coins);
        let wrong = client_proof(&set, "peggy", "open sesam", &new, &r);
        assert!(!server.finish("peggy", &new, &wrong));
        let log = server.log.join("\n");
        assert!(!log.contains("open sesame"));
        assert!(!log.contains(&hex(&set.step_bytes(&x))));
    }
}
