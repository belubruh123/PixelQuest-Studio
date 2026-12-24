//! Signing for Android apps: SHA-256 and ECDSA with the curve P-256. Android only installs signed
//! apps, and only takes an update that was signed with the same key.
//! (Small and slow on purpose: it signs one app at a time, on your own computer.)

pub fn sha256(data: &[u8]) -> [u8; 32] {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa,
        0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3,
        0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3, 0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
    ];
    let mut h: [u32; 8] = [0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19];
    let mut round = |b: &[u8]| {
        let mut w = [0u32; 64];
        for (i, c) in b.chunks_exact(4).enumerate() {
            w[i] = u32::from_be_bytes([c[0], c[1], c[2], c[3]]);
        }
        for i in 16..64 {
            let (a, e) = (w[i - 15], w[i - 2]);
            let s0 = a.rotate_right(7) ^ a.rotate_right(18) ^ (a >> 3);
            let s1 = e.rotate_right(17) ^ e.rotate_right(19) ^ (e >> 10);
            w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
        }
        let mut v = h;
        for i in 0..64 {
            let s1 = v[4].rotate_right(6) ^ v[4].rotate_right(11) ^ v[4].rotate_right(25);
            let ch = (v[4] & v[5]) ^ (!v[4] & v[6]);
            let t1 = v[7].wrapping_add(s1).wrapping_add(ch).wrapping_add(K[i]).wrapping_add(w[i]);
            let s0 = v[0].rotate_right(2) ^ v[0].rotate_right(13) ^ v[0].rotate_right(22);
            let t2 = s0.wrapping_add((v[0] & v[1]) ^ (v[0] & v[2]) ^ (v[1] & v[2]));
            v = [t1.wrapping_add(t2), v[0], v[1], v[2], v[3].wrapping_add(t1), v[4], v[5], v[6]];
        }
        h.iter_mut().zip(v).for_each(|(a, b)| *a = a.wrapping_add(b));
    };
    let full = data.len() / 64 * 64;
    data[..full].chunks_exact(64).for_each(&mut round);
    let mut end = data[full..].to_vec();
    end.push(0x80);
    while end.len() % 64 != 56 {
        end.push(0);
    }
    end.extend_from_slice(&(data.len() as u64 * 8).to_be_bytes());
    end.chunks_exact(64).for_each(&mut round);
    let mut o = [0u8; 32];
    h.iter().enumerate().for_each(|(i, x)| o[i * 4..i * 4 + 4].copy_from_slice(&x.to_be_bytes()));
    o
}

fn hmac(key: &[u8; 32], data: &[u8]) -> [u8; 32] {
    let pad = |x: u8| -> Vec<u8> { (0..64).map(|i| key.get(i).copied().unwrap_or(0) ^ x).collect() };
    let inner = sha256(&[pad(0x36), data.to_vec()].concat());
    sha256(&[pad(0x5c), inner.to_vec()].concat())
}

// ---------------------------------------------------------------------------
// Numbers of 256 bits, the small end first
// ---------------------------------------------------------------------------

type N = [u64; 4];
const P: N = [0xffffffffffffffff, 0x00000000ffffffff, 0x0000000000000000, 0xffffffff00000001];
const ORDER: N = [0xf3b9cac2fc632551, 0xbce6faada7179e84, 0xffffffffffffffff, 0xffffffff00000000];
const GX: N = [0xf4a13945d898c296, 0x77037d812deb33a0, 0xf8bce6e563a440f2, 0x6b17d1f2e12c4247];
const GY: N = [0xcbb6406837bf51f5, 0x2bce33576b315ece, 0x8ee7eb4a7c0f9e16, 0x4fe342e2fe1a7f9b];

fn from_bytes(b: &[u8]) -> N {
    let mut n = [0; 4];
    b.chunks_exact(8).enumerate().for_each(|(i, c)| n[3 - i] = u64::from_be_bytes(c.try_into().unwrap_or([0; 8])));
    n
}
fn to_bytes(n: &N) -> [u8; 32] {
    let mut b = [0; 32];
    (0..4).for_each(|i| b[i * 8..i * 8 + 8].copy_from_slice(&n[3 - i].to_be_bytes()));
    b
}
fn is_zero(a: &N) -> bool {
    a.iter().all(|x| *x == 0)
}
fn less(a: &N, b: &N) -> bool {
    a.iter().rev().cmp(b.iter().rev()).is_lt()
}
/// a - b, and whether it went below zero.
fn sub(a: &N, b: &N) -> (N, bool) {
    let (mut o, mut c) = ([0; 4], false);
    for i in 0..4 {
        let (x, c1) = a[i].overflowing_sub(b[i]);
        let (x, c2) = x.overflowing_sub(c as u64);
        (o[i], c) = (x, c1 || c2);
    }
    (o, c)
}
fn add(a: &N, b: &N) -> (N, bool) {
    let (mut o, mut c) = ([0; 4], false);
    for i in 0..4 {
        let (x, c1) = a[i].overflowing_add(b[i]);
        let (x, c2) = x.overflowing_add(c as u64);
        (o[i], c) = (x, c1 || c2);
    }
    (o, c)
}
fn add_mod(a: &N, b: &N, m: &N) -> N {
    let (s, over) = add(a, b);
    if over || !less(&s, m) { sub(&s, m).0 } else { s }
}
fn sub_mod(a: &N, b: &N, m: &N) -> N {
    let (s, below) = sub(a, b);
    if below { add(&s, m).0 } else { s }
}
fn mul_mod(a: &N, b: &N, m: &N) -> N {
    let mut w = [0u64; 8];
    for i in 0..4 {
        let mut c = 0u128;
        for j in 0..4 {
            c += a[i] as u128 * b[j] as u128 + w[i + j] as u128;
            w[i + j] = c as u64;
            c >>= 64;
        }
        w[i + 4] = c as u64;
    }
    // long division, bit by bit
    let mut r: N = [0; 4];
    for k in (0..512).rev() {
        let top = r[3] >> 63 != 0;
        for i in (1..4).rev() {
            r[i] = r[i] << 1 | r[i - 1] >> 63;
        }
        r[0] = r[0] << 1 | (w[k / 64] >> (k % 64) & 1);
        if top || !less(&r, m) {
            r = sub(&r, m).0;
        }
    }
    r
}
/// 1 / a, for a prime m.
fn invert(a: &N, m: &N) -> N {
    let e = sub(m, &[2, 0, 0, 0]).0;
    let mut o = [1, 0, 0, 0];
    for k in (0..256).rev() {
        o = mul_mod(&o, &o, m);
        if e[k / 64] >> (k % 64) & 1 == 1 {
            o = mul_mod(&o, a, m);
        }
    }
    o
}

/// A point (x / z², y / z³). z = 0: the point far away.
type Pt = (N, N, N);

fn double(p: &Pt) -> Pt {
    let (x, y, z) = p;
    let m = |a: &N, b: &N| mul_mod(a, b, &P);
    let two = |a: &N| add_mod(a, a, &P);
    let zz = m(z, z);
    // 3 (x - z²)(x + z²)
    let s = m(&sub_mod(x, &zz, &P), &add_mod(x, &zz, &P));
    let s = add_mod(&two(&s), &s, &P);
    let yy = m(y, y);
    let b = two(&two(&m(x, &yy)));
    let x3 = sub_mod(&m(&s, &s), &two(&b), &P);
    let y4 = two(&two(&two(&m(&yy, &yy))));
    let y3 = sub_mod(&m(&s, &sub_mod(&b, &x3, &P)), &y4, &P);
    (x3, y3, two(&m(y, z)))
}
fn plus(p: &Pt, q: &Pt) -> Pt {
    if is_zero(&p.2) {
        return *q;
    }
    if is_zero(&q.2) {
        return *p;
    }
    let m = |a: &N, b: &N| mul_mod(a, b, &P);
    let (z1, z2) = (m(&p.2, &p.2), m(&q.2, &q.2));
    let (u1, u2) = (m(&p.0, &z2), m(&q.0, &z1));
    let (s1, s2) = (m(&p.1, &m(&z2, &q.2)), m(&q.1, &m(&z1, &p.2)));
    let (h, r) = (sub_mod(&u2, &u1, &P), sub_mod(&s2, &s1, &P));
    if is_zero(&h) {
        return if is_zero(&r) { double(p) } else { ([1, 0, 0, 0], [1, 0, 0, 0], [0; 4]) };
    }
    let hh = m(&h, &h);
    let hhh = m(&hh, &h);
    let v = m(&u1, &hh);
    let x = sub_mod(&sub_mod(&m(&r, &r), &hhh, &P), &add_mod(&v, &v, &P), &P);
    let y = sub_mod(&m(&r, &sub_mod(&v, &x, &P)), &m(&s1, &hhh), &P);
    (x, y, m(&m(&p.2, &q.2), &h))
}
/// k times the starting point of the curve, as (x, y).
fn times(k: &N) -> (N, N) {
    let g = (GX, GY, [1, 0, 0, 0]);
    let mut o: Pt = ([1, 0, 0, 0], [1, 0, 0, 0], [0; 4]);
    for i in (0..256).rev() {
        o = double(&o);
        if k[i / 64] >> (i % 64) & 1 == 1 {
            o = plus(&o, &g);
        }
    }
    let z = invert(&o.2, &P);
    let zz = mul_mod(&z, &z, &P);
    (mul_mod(&o.0, &zz, &P), mul_mod(&o.1, &mul_mod(&zz, &z, &P), &P))
}

// ---------------------------------------------------------------------------
// The key
// ---------------------------------------------------------------------------

pub struct Key {
    secret: N,
    /// 04, x, y
    public: [u8; 65],
}

/// A value with its kind and length, the way certificates are written (DER).
pub fn der(kind: u8, parts: &[&[u8]]) -> Vec<u8> {
    let body = parts.concat();
    let mut o = vec![kind];
    match body.len() {
        n if n < 128 => o.push(n as u8),
        n if n < 256 => o.extend([0x81, n as u8]),
        n => o.extend([0x82, (n >> 8) as u8, n as u8]),
    }
    o.extend(body);
    o
}
fn der_num(n: &N) -> Vec<u8> {
    let b = to_bytes(n);
    let skip = b.iter().take(31).take_while(|x| **x == 0).count();
    let zero: &[u8] = if b[skip] >= 128 { &[0] } else { &[] };
    der(2, &[zero, &b[skip..]])
}
/// ecdsa-with-SHA256
const ECDSA: &[u8] = &[0x30, 0x0a, 0x06, 0x08, 0x2a, 0x86, 0x48, 0xce, 0x3d, 0x04, 0x03, 0x02];

impl Key {
    /// From 32 random bytes. None: this one number in a few billion billions can't be used.
    pub fn new(secret: &[u8; 32]) -> Option<Key> {
        let secret = from_bytes(secret);
        if is_zero(&secret) || !less(&secret, &ORDER) {
            return None;
        }
        let (x, y) = times(&secret);
        let mut public = [4u8; 65];
        public[1..33].copy_from_slice(&to_bytes(&x));
        public[33..].copy_from_slice(&to_bytes(&y));
        Some(Key { secret, public })
    }
    /// Sign a text (ECDSA with SHA-256; the "random" number comes from the text, RFC 6979).
    pub fn sign(&self, data: &[u8]) -> Vec<u8> {
        let hash = sha256(data);
        let z = from_bytes(&hash);
        let z = if less(&z, &ORDER) { z } else { sub(&z, &ORDER).0 };
        let seed = [to_bytes(&self.secret), to_bytes(&z)].concat();
        let (mut k, mut v) = ([0u8; 32], [1u8; 32]);
        for b in [0u8, 1] {
            k = hmac(&k, &[&v[..], &[b], &seed].concat());
            v = hmac(&k, &v);
        }
        loop {
            v = hmac(&k, &v);
            let n = from_bytes(&v);
            if !is_zero(&n) && less(&n, &ORDER) {
                let x = times(&n).0;
                let r = if less(&x, &ORDER) { x } else { sub(&x, &ORDER).0 };
                let s = mul_mod(&invert(&n, &ORDER), &add_mod(&z, &mul_mod(&r, &self.secret, &ORDER), &ORDER), &ORDER);
                if !is_zero(&r) && !is_zero(&s) {
                    return der(0x30, &[&der_num(&r), &der_num(&s)]);
                }
            }
            k = hmac(&k, &[&v[..], &[0]].concat());
            v = hmac(&k, &v);
        }
    }
    /// The public half, as certificates write it.
    pub fn public(&self) -> Vec<u8> {
        let kind = der(0x30, &[&[0x06, 0x07, 0x2a, 0x86, 0x48, 0xce, 0x3d, 0x02, 0x01], &[0x06, 0x08, 0x2a, 0x86, 0x48, 0xce, 0x3d, 0x03, 0x01, 0x07]]);
        der(0x30, &[&kind, &der(3, &[&[0], &self.public])])
    }
    /// A certificate that says: this key belongs to `name`. Good until 2049.
    pub fn certificate(&self, name: &str) -> Vec<u8> {
        let who = der(0x30, &[&der(0x31, &[&der(0x30, &[&[0x06, 0x03, 0x55, 0x04, 0x03], &der(0x0c, &[name.as_bytes()])])])]);
        let time = der(0x30, &[&der(0x17, &[b"240101000000Z"]), &der(0x17, &[b"491231235959Z"])]);
        let serial = &sha256(&self.public)[..8];
        let tbs = der(0x30, &[&der(2, &[&[1], serial]), ECDSA, &who, &time, &who, &self.public()]);
        let sig = self.sign(&tbs);
        der(0x30, &[&tbs, ECDSA, &der(3, &[&[0], &sig])])
    }
}

/// Checks with the examples of the standard (RFC 6979, A.2.5).
pub fn check() -> Result<(), String> {
    let hex = |b: &[u8]| b.iter().map(|x| format!("{x:02X}")).collect::<String>();
    let un = |s: &str| -> Vec<u8> { (0..s.len() / 2).map(|i| u8::from_str_radix(&s[i * 2..i * 2 + 2], 16).unwrap_or(0)).collect() };
    let want = |what: &str, a: String, b: &str| if a == b { Ok(()) } else { Err(format!("{what}: {a}, not {b}")) };
    want("sha256", hex(&sha256(b"abc")), "BA7816BF8F01CFEA414140DE5DAE2223B00361A396177A9CB410FF61F20015AD")?;
    want("sha256 of a long text", hex(&sha256(&[b'a'; 1000])), "41EDECE42D63E8D9BF515A9BA6932E1C20CBC9F5A5D134645ADB5DB1B9737EA3")?;
    let key = Key::new(&un("C9AFA9D845BA75166B5C215767B1D6934E50C3DB36E89B127B8A622B120F6721").try_into().unwrap_or([0; 32])).ok_or("no key")?;
    want("public key", hex(&key.public[1..]), "60FED4BA255A9D31C961EB74C6356D68C049B8923B61FA6CE669622E60F29FB67903FE1008B8BC99A41AE9E95628BC64F2F1B20C2D7E9F5177A3C294D4462299")?;
    let sig = der(0x30, &[&der_num(&from_bytes(&un("EFD48B2AACB6A8FD1140DD9CD45E81D69D2C877B56AAF991C34D0EA84EAF3716"))), &der_num(&from_bytes(&un("F7CB1C942D657C41D436C7A1B6E29F65F3E900DBB9AFF4064DC4AB2F843ACDA8")))]);
    want("signature", hex(&key.sign(b"sample")), &hex(&sig))
}
