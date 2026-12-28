use super::value::Value;
use std::collections::HashMap;

// =========================================================================
// Pure Rust Zero-Dependency SHA-256 Implementation (FIPS 180-4)
// =========================================================================

const K256: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

pub fn sha256_bytes(input: &[u8]) -> [u8; 32] {
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];

    let bit_len = (input.len() as u64) * 8;
    let mut msg = input.to_vec();
    msg.push(0x80);
    while (msg.len() % 64) != 56 {
        msg.push(0x00);
    }
    msg.extend_from_slice(&bit_len.to_be_bytes());

    for chunk in msg.as_chunks::<64>().0 {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                chunk[i * 4],
                chunk[i * 4 + 1],
                chunk[i * 4 + 2],
                chunk[i * 4 + 3],
            ]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }

        let mut a = h[0];
        let mut b = h[1];
        let mut c = h[2];
        let mut d = h[3];
        let mut e = h[4];
        let mut f = h[5];
        let mut g = h[6];
        let mut h_var = h[7];

        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = h_var
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K256[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);

            h_var = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }

        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
        h[5] = h[5].wrapping_add(f);
        h[6] = h[6].wrapping_add(g);
        h[7] = h[7].wrapping_add(h_var);
    }

    let mut out = [0u8; 32];
    for (i, val) in h.iter().enumerate() {
        let bytes = val.to_be_bytes();
        out[i * 4..i * 4 + 4].copy_from_slice(&bytes);
    }
    out
}

pub fn sha256(input: &[u8]) -> String {
    let bytes = sha256_bytes(input);
    let mut s = String::with_capacity(64);
    for b in bytes {
        s.push_str(&format!("{:02x}", b));
    }
    s
}

// =========================================================================
// Pure Rust Zero-Dependency SHA-1 Implementation (FIPS 180-1 / RFC 3174)
// =========================================================================

pub fn sha1_bytes(input: &[u8]) -> [u8; 20] {
    let mut h0: u32 = 0x67452301;
    let mut h1: u32 = 0xefcdab89;
    let mut h2: u32 = 0x98badcfe;
    let mut h3: u32 = 0x10325476;
    let mut h4: u32 = 0xc3d2e1f0;

    let bit_len = (input.len() as u64) * 8;
    let mut msg = input.to_vec();
    msg.push(0x80);
    while (msg.len() % 64) != 56 {
        msg.push(0x00);
    }
    msg.extend_from_slice(&bit_len.to_be_bytes());

    for chunk in msg.as_chunks::<64>().0 {
        let mut w = [0u32; 80];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                chunk[i * 4],
                chunk[i * 4 + 1],
                chunk[i * 4 + 2],
                chunk[i * 4 + 3],
            ]);
        }
        for i in 16..80 {
            w[i] = (w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16]).rotate_left(1);
        }

        let mut a = h0;
        let mut b = h1;
        let mut c = h2;
        let mut d = h3;
        let mut e = h4;

        for (i, &w_i) in w.iter().enumerate() {
            let (f, k) = if i < 20 {
                ((b & c) | ((!b) & d), 0x5a827999u32)
            } else if i < 40 {
                (b ^ c ^ d, 0x6ed9eba1u32)
            } else if i < 60 {
                ((b & c) | (b & d) | (c & d), 0x8f1bbcdcu32)
            } else {
                (b ^ c ^ d, 0xca62c1d6u32)
            };

            let temp = a
                .rotate_left(5)
                .wrapping_add(f)
                .wrapping_add(e)
                .wrapping_add(k)
                .wrapping_add(w_i);
            e = d;
            d = c;
            c = b.rotate_left(30);
            b = a;
            a = temp;
        }

        h0 = h0.wrapping_add(a);
        h1 = h1.wrapping_add(b);
        h2 = h2.wrapping_add(c);
        h3 = h3.wrapping_add(d);
        h4 = h4.wrapping_add(e);
    }

    let mut out = [0u8; 20];
    out[0..4].copy_from_slice(&h0.to_be_bytes());
    out[4..8].copy_from_slice(&h1.to_be_bytes());
    out[8..12].copy_from_slice(&h2.to_be_bytes());
    out[12..16].copy_from_slice(&h3.to_be_bytes());
    out[16..20].copy_from_slice(&h4.to_be_bytes());
    out
}

pub fn sha1(input: &[u8]) -> String {
    let bytes = sha1_bytes(input);
    let mut s = String::with_capacity(40);
    for b in bytes {
        s.push_str(&format!("{:02x}", b));
    }
    s
}

/// Computes RFC 6455 Sec-WebSocket-Accept token: base64(sha1(key + GUID))
pub fn sec_websocket_accept(key: &str) -> String {
    const WS_GUID: &str = "258EAFA5-E914-47DA-95CA-C5AB0DC85B11";
    let concatenated = format!("{}{}", key.trim(), WS_GUID);
    let digest = sha1_bytes(concatenated.as_bytes());
    base64_encode(&digest)
}

// =========================================================================
// Pure Rust Zero-Dependency MD5 Implementation (RFC 1321)
// =========================================================================

pub fn md5(input: &[u8]) -> String {
    let mut a: u32 = 0x67452301;
    let mut b: u32 = 0xefcdab89;
    let mut c: u32 = 0x98badcfe;
    let mut d: u32 = 0x10325476;

    let bit_len = (input.len() as u64) * 8;
    let mut msg = input.to_vec();
    msg.push(0x80);
    while (msg.len() % 64) != 56 {
        msg.push(0x00);
    }
    msg.extend_from_slice(&bit_len.to_le_bytes());

    let s = [
        7, 12, 17, 22, 7, 12, 17, 22, 7, 12, 17, 22, 7, 12, 17, 22, 5, 9, 14, 20, 5, 9, 14, 20, 5,
        9, 14, 20, 5, 9, 14, 20, 4, 11, 16, 23, 4, 11, 16, 23, 4, 11, 16, 23, 4, 11, 16, 23, 6, 10,
        15, 21, 6, 10, 15, 21, 6, 10, 15, 21, 6, 10, 15, 21,
    ];

    let k: [u32; 64] = [
        0xd76aa478, 0xe8c7b756, 0x242070db, 0xc1bdceee, 0xf57c0faf, 0x4787c62a, 0xa8304613,
        0xfd469501, 0x698098d8, 0x8b44f7af, 0xffff5bb1, 0x895cd7be, 0x6b901122, 0xfd987193,
        0xa679438e, 0x49b40821, 0xf61e2562, 0xc040b340, 0x265e5a51, 0xe9b6c7aa, 0xd62f105d,
        0x02441453, 0xd8a1e681, 0xe7d3fbc8, 0x21e1cde6, 0xc33707d6, 0xf4d50d87, 0x455a14ed,
        0xa9e3e905, 0xfcefa3f8, 0x676f02d9, 0x8d2a4c8a, 0xfffa3942, 0x8771f681, 0x6d9d6122,
        0xfde5380c, 0xa4beea44, 0x4bdecfa9, 0xf6bb4b60, 0xbebfbc70, 0x289b7ec6, 0xeaa127fa,
        0xd4ef3085, 0x04881d05, 0xd9d4d039, 0xe6db99e5, 0x1fa27cf8, 0xc4ac5665, 0xf4292244,
        0x432aff97, 0xab9423a7, 0xfc93a039, 0x655b59c3, 0x8f0ccc92, 0xffeff47d, 0x85845dd1,
        0x6fa87e4f, 0xfe2ce6e0, 0xa3014314, 0x4e0811a1, 0xf7537e82, 0xbd3af235, 0x2ad7d2bb,
        0xeb86d391,
    ];

    for chunk in msg.as_chunks::<64>().0 {
        let mut m = [0u32; 16];
        for i in 0..16 {
            m[i] = u32::from_le_bytes([
                chunk[i * 4],
                chunk[i * 4 + 1],
                chunk[i * 4 + 2],
                chunk[i * 4 + 3],
            ]);
        }

        let (mut aa, mut bb, mut cc, mut dd) = (a, b, c, d);

        for i in 0..64 {
            let (f, g) = match i {
                0..=15 => ((bb & cc) | ((!bb) & dd), i),
                16..=31 => ((dd & bb) | ((!dd) & cc), (5 * i + 1) % 16),
                32..=47 => (bb ^ cc ^ dd, (3 * i + 5) % 16),
                _ => (cc ^ (bb | (!dd)), (7 * i) % 16),
            };

            let temp = dd;
            dd = cc;
            cc = bb;
            bb = bb.wrapping_add(
                aa.wrapping_add(f)
                    .wrapping_add(k[i])
                    .wrapping_add(m[g])
                    .rotate_left(s[i]),
            );
            aa = temp;
        }

        a = a.wrapping_add(aa);
        b = b.wrapping_add(bb);
        c = c.wrapping_add(cc);
        d = d.wrapping_add(dd);
    }

    let mut out = [0u8; 16];
    out[0..4].copy_from_slice(&a.to_le_bytes());
    out[4..8].copy_from_slice(&b.to_le_bytes());
    out[8..12].copy_from_slice(&c.to_le_bytes());
    out[12..16].copy_from_slice(&d.to_le_bytes());

    let mut res = String::with_capacity(32);
    for b in out {
        res.push_str(&format!("{:02x}", b));
    }
    res
}

// =========================================================================
// Pure Rust Base64 Implementation (RFC 4648)
// =========================================================================

const B64_CHARS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

pub fn base64_encode(input: &[u8]) -> String {
    let mut out = String::new();
    let chunks = input.chunks(3);

    for chunk in chunks {
        let b0 = chunk[0];
        let b1 = if chunk.len() > 1 { chunk[1] } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] } else { 0 };

        out.push(B64_CHARS[(b0 >> 2) as usize] as char);
        out.push(B64_CHARS[(((b0 & 0x03) << 4) | (b1 >> 4)) as usize] as char);

        if chunk.len() > 1 {
            out.push(B64_CHARS[(((b1 & 0x0F) << 2) | (b2 >> 6)) as usize] as char);
        } else {
            out.push('=');
        }

        if chunk.len() > 2 {
            out.push(B64_CHARS[(b2 & 0x3F) as usize] as char);
        } else {
            out.push('=');
        }
    }

    out
}

pub fn base64_decode(input: &str) -> Result<Vec<u8>, String> {
    let clean = input.trim().replace(['\r', '\n', ' '], "");
    if clean.is_empty() {
        return Ok(Vec::new());
    }

    let decode_table = |c: u8| -> Option<u8> {
        match c {
            b'A'..=b'Z' => Some(c - b'A'),
            b'a'..=b'z' => Some(c - b'a' + 26),
            b'0'..=b'9' => Some(c - b'0' + 52),
            b'+' => Some(62),
            b'/' => Some(63),
            _ => None,
        }
    };

    let mut out = Vec::new();
    let bytes = clean.as_bytes();

    for chunk in bytes.chunks(4) {
        if chunk.len() < 4 {
            return Err("Invalid Base64 chunk length".into());
        }

        let c0 = decode_table(chunk[0])
            .ok_or_else(|| format!("Invalid Base64 char: {}", chunk[0] as char))?;
        let c1 = decode_table(chunk[1])
            .ok_or_else(|| format!("Invalid Base64 char: {}", chunk[1] as char))?;

        out.push((c0 << 2) | (c1 >> 4));

        if chunk[2] != b'=' {
            let c2 = decode_table(chunk[2])
                .ok_or_else(|| format!("Invalid Base64 char: {}", chunk[2] as char))?;
            out.push(((c1 & 0x0F) << 4) | (c2 >> 2));

            if chunk[3] != b'=' {
                let c3 = decode_table(chunk[3])
                    .ok_or_else(|| format!("Invalid Base64 char: {}", chunk[3] as char))?;
                out.push(((c2 & 0x03) << 6) | c3);
            }
        }
    }

    Ok(out)
}

// =========================================================================
// HMAC-SHA256 (RFC 2104)
// =========================================================================

pub fn hmac_sha256_bytes(key: &[u8], message: &[u8]) -> [u8; 32] {
    let mut k = [0u8; 64];
    if key.len() > 64 {
        let hash = sha256_bytes(key);
        k[..32].copy_from_slice(&hash);
    } else {
        k[..key.len()].copy_from_slice(key);
    }

    let mut k_ipad = [0u8; 64];
    let mut k_opad = [0u8; 64];
    for i in 0..64 {
        k_ipad[i] = k[i] ^ 0x36;
        k_opad[i] = k[i] ^ 0x5c;
    }

    let mut inner = k_ipad.to_vec();
    inner.extend_from_slice(message);
    let inner_hash = sha256_bytes(&inner);

    let mut outer = k_opad.to_vec();
    outer.extend_from_slice(&inner_hash);
    sha256_bytes(&outer)
}

pub fn hmac_sha256(key: &[u8], message: &[u8]) -> String {
    let outer_hash = hmac_sha256_bytes(key, message);
    let mut res = String::with_capacity(64);
    for b in outer_hash {
        res.push_str(&format!("{:02x}", b));
    }
    res
}

// =========================================================================
// Constant-Time Comparison (Timing Side-Channel Resistant)
// =========================================================================

pub fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff: u8 = 0;
    for (x, y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

// =========================================================================
// PBKDF2-HMAC-SHA256 Key Derivation (RFC 2898 / NIST SP 800-132)
// =========================================================================

pub fn pbkdf2_hmac_sha256(password: &[u8], salt: &[u8], iterations: u32, dk_len: usize) -> Vec<u8> {
    let iters = iterations.max(1);
    let blocks = dk_len.div_ceil(32);
    let mut derived = Vec::with_capacity(blocks * 32);

    for block_idx in 1..=(blocks as u32) {
        let mut salt_block = Vec::with_capacity(salt.len() + 4);
        salt_block.extend_from_slice(salt);
        salt_block.extend_from_slice(&block_idx.to_be_bytes());

        let mut u = hmac_sha256_bytes(password, &salt_block);
        let mut t = u;

        for _ in 1..iters {
            u = hmac_sha256_bytes(password, &u);
            for i in 0..32 {
                t[i] ^= u[i];
            }
        }
        derived.extend_from_slice(&t);
    }

    derived.truncate(dk_len);
    derived
}

// =========================================================================
// ChaCha20-Poly1305 AEAD (RFC 8439 §2.8)
// =========================================================================
//
// This is the real RFC 8439 construction: the Poly1305 one-time key is the
// first 32 bytes of the ChaCha20 block with counter 0, the plaintext is
// encrypted with ChaCha20 starting at counter 1, and the 16-byte Poly1305
// tag authenticates `aad || pad16(aad) || ciphertext || pad16(ciphertext)
// || len(aad) as u64 LE || len(ciphertext) as u64 LE`.
//
// BREAKING CHANGE: earlier Aether versions appended a 32-byte HMAC-SHA256
// tag instead of the 16-byte Poly1305 tag. Tokens produced by those
// versions will NOT decrypt with this code (and vice versa); re-encrypt
// any stored tokens. The `encrypt_aead`/`decrypt_aead` signatures and the
// Aether-level `Crypto.encrypt_aead`/`Crypto.decrypt_aead` API are
// unchanged.
//
// Key/nonce caveat: the string API below normalizes the caller's key and
// nonce strings by hashing them with SHA-256 (key = SHA-256(key_str),
// nonce = first 12 bytes of SHA-256(nonce_str)). Hashing is NOT a
// password KDF and adds no entropy: a weak/passphrase key string stays
// weak (run it through `Crypto.pbkdf2` with a random salt first), and the
// nonce string must still be unique for every message encrypted under
// the same key — reusing a (key, nonce) pair with ChaCha20-Poly1305
// leaks the XOR of the plaintexts and the Poly1305 one-time key.
// Prefer a fresh random nonce (e.g. `Crypto.random_hex(12)`) per message.

#[inline]
fn quarter_round(state: &mut [u32; 16], a: usize, b: usize, c: usize, d: usize) {
    state[a] = state[a].wrapping_add(state[b]);
    state[d] ^= state[a];
    state[d] = state[d].rotate_left(16);

    state[c] = state[c].wrapping_add(state[d]);
    state[b] ^= state[c];
    state[b] = state[b].rotate_left(12);

    state[a] = state[a].wrapping_add(state[b]);
    state[d] ^= state[a];
    state[d] = state[d].rotate_left(8);

    state[c] = state[c].wrapping_add(state[d]);
    state[b] ^= state[c];
    state[b] = state[b].rotate_left(7);
}

pub fn chacha20_block(key: &[u8; 32], counter: u32, nonce: &[u8; 12]) -> [u8; 64] {
    let mut state = [0u32; 16];
    state[0] = 0x6170_7865; // "expa"
    state[1] = 0x3320_646e; // "nd 3"
    state[2] = 0x7962_2d32; // "2-by"
    state[3] = 0x6b20_6574; // "te k"

    for i in 0..8 {
        state[4 + i] =
            u32::from_le_bytes([key[i * 4], key[i * 4 + 1], key[i * 4 + 2], key[i * 4 + 3]]);
    }
    state[12] = counter;
    for i in 0..3 {
        state[13 + i] = u32::from_le_bytes([
            nonce[i * 4],
            nonce[i * 4 + 1],
            nonce[i * 4 + 2],
            nonce[i * 4 + 3],
        ]);
    }

    let mut working = state;
    for _ in 0..10 {
        // Column rounds
        quarter_round(&mut working, 0, 4, 8, 12);
        quarter_round(&mut working, 1, 5, 9, 13);
        quarter_round(&mut working, 2, 6, 10, 14);
        quarter_round(&mut working, 3, 7, 11, 15);
        // Diagonal rounds
        quarter_round(&mut working, 0, 5, 10, 15);
        quarter_round(&mut working, 1, 6, 11, 12);
        quarter_round(&mut working, 2, 7, 8, 13);
        quarter_round(&mut working, 3, 4, 9, 14);
    }

    let mut out = [0u8; 64];
    for i in 0..16 {
        let word = working[i].wrapping_add(state[i]);
        out[i * 4..i * 4 + 4].copy_from_slice(&word.to_le_bytes());
    }
    out
}

pub fn chacha20_xor(
    key: &[u8; 32],
    initial_counter: u32,
    nonce: &[u8; 12],
    data: &[u8],
) -> Vec<u8> {
    let mut out = Vec::with_capacity(data.len());
    for (block_idx, chunk) in data.chunks(64).enumerate() {
        let keystream = chacha20_block(key, initial_counter.wrapping_add(block_idx as u32), nonce);
        for (i, &b) in chunk.iter().enumerate() {
            out.push(b ^ keystream[i]);
        }
    }
    out
}

fn normalize_key_nonce(key_str: &str, nonce_str: &str) -> ([u8; 32], [u8; 12]) {
    // See the module caveat above: SHA-256 normalization only reshapes the
    // strings to 32/12 bytes; it is not a KDF and does not make a reused
    // nonce safe.
    let key = sha256_bytes(key_str.as_bytes());
    let nonce_hash = sha256_bytes(nonce_str.as_bytes());
    let mut nonce = [0u8; 12];
    nonce.copy_from_slice(&nonce_hash[0..12]);
    (key, nonce)
}

/// Poly1305 one-time authenticator (RFC 8439 §2.5), 26-bit limb
/// implementation. `key` is the 32-byte one-time key (r || s); r is
/// clamped as specified in §2.5.2. The key must never be reused.
pub fn poly1305_mac(key: &[u8; 32], message: &[u8]) -> [u8; 16] {
    const MASK: u64 = (1 << 26) - 1;
    let load32 = |b: &[u8]| -> u64 { u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as u64 };

    // Clamped r in 26-bit limbs (clamp masks folded in).
    let r0 = load32(&key[0..4]) & 0x3ff_ffff;
    let r1 = (load32(&key[3..7]) >> 2) & 0x3ff_ff03;
    let r2 = (load32(&key[6..10]) >> 4) & 0x3ff_c0ff;
    let r3 = (load32(&key[9..13]) >> 6) & 0x3f0_3fff;
    let r4 = (load32(&key[12..16]) >> 8) & 0x00f_ffff;
    let (s1, s2, s3, s4) = (r1 * 5, r2 * 5, r3 * 5, r4 * 5);

    let (mut h0, mut h1, mut h2, mut h3, mut h4) = (0u64, 0u64, 0u64, 0u64, 0u64);

    for chunk in message.chunks(16) {
        // Append the 1 byte after the block (§2.5.2: n += 2^(8*len)).
        let mut block = [0u8; 16];
        block[..chunk.len()].copy_from_slice(chunk);
        let hibit = if chunk.len() == 16 {
            1u64 << 24
        } else {
            block[chunk.len()] = 1;
            0
        };
        h0 += load32(&block[0..4]) & MASK;
        h1 += (load32(&block[3..7]) >> 2) & MASK;
        h2 += (load32(&block[6..10]) >> 4) & MASK;
        h3 += (load32(&block[9..13]) >> 6) & MASK;
        h4 += (load32(&block[12..16]) >> 8) | hibit;

        // h = (h + block) * r mod (2^130 - 5)
        let d0 = h0 * r0 + h1 * s4 + h2 * s3 + h3 * s2 + h4 * s1;
        let mut d1 = h0 * r1 + h1 * r0 + h2 * s4 + h3 * s3 + h4 * s2;
        let mut d2 = h0 * r2 + h1 * r1 + h2 * r0 + h3 * s4 + h4 * s3;
        let mut d3 = h0 * r3 + h1 * r2 + h2 * r1 + h3 * r0 + h4 * s4;
        let mut d4 = h0 * r4 + h1 * r3 + h2 * r2 + h3 * r1 + h4 * r0;

        let mut c = d0 >> 26;
        h0 = d0 & MASK;
        d1 += c;
        c = d1 >> 26;
        h1 = d1 & MASK;
        d2 += c;
        c = d2 >> 26;
        h2 = d2 & MASK;
        d3 += c;
        c = d3 >> 26;
        h3 = d3 & MASK;
        d4 += c;
        c = d4 >> 26;
        h4 = d4 & MASK;
        h0 += c * 5;
        c = h0 >> 26;
        h0 &= MASK;
        h1 += c;
    }

    // Full carry propagation.
    let mut c = h1 >> 26;
    h1 &= MASK;
    h2 += c;
    c = h2 >> 26;
    h2 &= MASK;
    h3 += c;
    c = h3 >> 26;
    h3 &= MASK;
    h4 += c;
    c = h4 >> 26;
    h4 &= MASK;
    h0 += c * 5;
    c = h0 >> 26;
    h0 &= MASK;
    h1 += c;

    // Compute h + -p and select it iff h >= p (branch-free).
    let mut g0 = h0 + 5;
    c = g0 >> 26;
    g0 &= MASK;
    let mut g1 = h1 + c;
    c = g1 >> 26;
    g1 &= MASK;
    let mut g2 = h2 + c;
    c = g2 >> 26;
    g2 &= MASK;
    let mut g3 = h3 + c;
    c = g3 >> 26;
    g3 &= MASK;
    let g4 = h4 as i64 + c as i64 - (1i64 << 26);

    // mask = all-ones iff h >= p (g4 >= 0).
    let mask = !((g4 >> 63) as u64); // g4<0 -> 0, else u64::MAX
    let nmask = !mask;
    h0 = (h0 & nmask) | (g0 & mask);
    h1 = (h1 & nmask) | (g1 & mask);
    h2 = (h2 & nmask) | (g2 & mask);
    h3 = (h3 & nmask) | (g3 & mask);
    h4 = (h4 & nmask) | ((g4 as u64) & mask);

    // Serialize h mod 2^128 and add s (key[16..32]).
    let f0 = (h0 | (h1 << 26)) as u32 as u64;
    let f1 = ((h1 >> 6) | (h2 << 20)) as u32 as u64;
    let f2 = ((h2 >> 12) | (h3 << 14)) as u32 as u64;
    let f3 = ((h3 >> 18) | (h4 << 8)) as u32 as u64;

    let mut out = [0u8; 16];
    let mut acc = f0 + load32(&key[16..20]);
    out[0..4].copy_from_slice(&(acc as u32).to_le_bytes());
    acc = f1 + load32(&key[20..24]) + (acc >> 32);
    out[4..8].copy_from_slice(&(acc as u32).to_le_bytes());
    acc = f2 + load32(&key[24..28]) + (acc >> 32);
    out[8..12].copy_from_slice(&(acc as u32).to_le_bytes());
    acc = f3 + load32(&key[28..32]) + (acc >> 32);
    out[12..16].copy_from_slice(&(acc as u32).to_le_bytes());
    out
}

/// RFC 8439 §2.8 Poly1305 tag over the padded AAD/ciphertext framing.
fn compute_aead_tag(key: &[u8; 32], nonce: &[u8; 12], aad: &[u8], ciphertext: &[u8]) -> [u8; 16] {
    // One-time Poly1305 key: first 32 bytes of the counter-0 block.
    let block0 = chacha20_block(key, 0, nonce);
    let mut poly_key = [0u8; 32];
    poly_key.copy_from_slice(&block0[0..32]);

    let mut mac_data = Vec::with_capacity(aad.len() + ciphertext.len() + 48);
    mac_data.extend_from_slice(aad);
    mac_data.resize(mac_data.len() + (16 - aad.len() % 16) % 16, 0);
    mac_data.extend_from_slice(ciphertext);
    mac_data.resize(mac_data.len() + (16 - ciphertext.len() % 16) % 16, 0);
    mac_data.extend_from_slice(&(aad.len() as u64).to_le_bytes());
    mac_data.extend_from_slice(&(ciphertext.len() as u64).to_le_bytes());
    poly1305_mac(&poly_key, &mac_data)
}

/// Raw RFC 8439 ChaCha20-Poly1305 encryption with a 32-byte key and
/// 12-byte nonce. Returns (ciphertext, 16-byte tag).
pub fn chacha20_poly1305_encrypt(
    key: &[u8; 32],
    nonce: &[u8; 12],
    plaintext: &[u8],
    aad: &[u8],
) -> (Vec<u8>, [u8; 16]) {
    let ciphertext = chacha20_xor(key, 1, nonce, plaintext);
    let tag = compute_aead_tag(key, nonce, aad, &ciphertext);
    (ciphertext, tag)
}

/// Raw RFC 8439 ChaCha20-Poly1305 decryption; verifies the tag in
/// constant time before decrypting.
pub fn chacha20_poly1305_decrypt(
    key: &[u8; 32],
    nonce: &[u8; 12],
    ciphertext: &[u8],
    aad: &[u8],
    tag: &[u8; 16],
) -> Result<Vec<u8>, String> {
    let expected_tag = compute_aead_tag(key, nonce, aad, ciphertext);
    if !constant_time_eq(tag, &expected_tag) {
        return Err(
            "CryptoError: AEAD authentication tag mismatch (tampered ciphertext or wrong key/AAD)"
                .to_string(),
        );
    }
    Ok(chacha20_xor(key, 1, nonce, ciphertext))
}

/// Encrypts `plaintext` with RFC 8439 ChaCha20-Poly1305 and appends the
/// 16-byte Poly1305 tag, returning a Base64-encoded AEAD token
/// (`base64(ciphertext || tag)`).
///
/// BREAKING: tokens from earlier Aether versions (32-byte HMAC-SHA256
/// tag) are not compatible. Key/nonce strings are SHA-256-normalized —
/// see the caveat at the top of this section; the nonce string must be
/// unique per message under the same key.
pub fn encrypt_aead(key_str: &str, nonce_str: &str, plaintext: &[u8], aad: &[u8]) -> String {
    let (key, nonce) = normalize_key_nonce(key_str, nonce_str);
    let (ciphertext, tag) = chacha20_poly1305_encrypt(&key, &nonce, plaintext, aad);

    let mut payload = Vec::with_capacity(ciphertext.len() + 16);
    payload.extend_from_slice(&ciphertext);
    payload.extend_from_slice(&tag);
    base64_encode(&payload)
}

/// Verifies the 16-byte Poly1305 tag in constant time and decrypts a
/// token produced by `encrypt_aead`.
pub fn decrypt_aead(
    key_str: &str,
    nonce_str: &str,
    encoded_payload: &str,
    aad: &[u8],
) -> Result<Vec<u8>, String> {
    let payload = base64_decode(encoded_payload)?;
    if payload.len() < 16 {
        return Err(
            "CryptoError: Invalid AEAD payload (shorter than authentication tag)".to_string(),
        );
    }
    let ct_len = payload.len() - 16;
    let ciphertext = &payload[0..ct_len];
    let mut tag = [0u8; 16];
    tag.copy_from_slice(&payload[ct_len..]);

    let (key, nonce) = normalize_key_nonce(key_str, nonce_str);
    chacha20_poly1305_decrypt(&key, &nonce, ciphertext, aad, &tag)
}

/// Fills `byte_len` bytes from the operating system's CSPRNG
/// (`/dev/urandom` on Unix, `BCryptGenRandom` with the system-preferred RNG
/// on Windows). Fails closed: on error or unsupported platforms it returns
/// Err instead of falling back to predictable time/counter-derived bytes.
pub fn random_bytes(byte_len: usize) -> Result<Vec<u8>, String> {
    let mut buf = vec![0u8; byte_len];
    #[cfg(unix)]
    {
        use std::io::Read;
        let mut f = std::fs::File::open("/dev/urandom")
            .map_err(|e| format!("CryptoError: OS CSPRNG unavailable: {}", e))?;
        f.read_exact(&mut buf)
            .map_err(|e| format!("CryptoError: OS CSPRNG read failed: {}", e))?;
    }
    #[cfg(windows)]
    {
        // BCRYPT_USE_SYSTEM_PREFERRED_RNG = 0x00000002
        #[link(name = "bcrypt")]
        extern "system" {
            fn BCryptGenRandom(
                h_algorithm: *mut std::ffi::c_void,
                pb_buffer: *mut u8,
                cb_buffer: u32,
                dw_flags: u32,
            ) -> i32;
        }
        let status = unsafe {
            BCryptGenRandom(
                std::ptr::null_mut(),
                buf.as_mut_ptr(),
                buf.len() as u32,
                0x0000_0002,
            )
        };
        if status != 0 {
            return Err(format!(
                "CryptoError: BCryptGenRandom failed with status {:#x}",
                status
            ));
        }
    }
    #[cfg(not(any(unix, windows)))]
    {
        return Err(
            "CryptoError: no OS CSPRNG available on this platform; refusing predictable random"
                .to_string(),
        );
    }
    Ok(buf)
}

/// Hex-encoded OS-CSPRNG bytes (see `random_bytes`). Suitable for nonces/tokens.
pub fn random_hex(byte_len: usize) -> Result<String, String> {
    let bytes = random_bytes(byte_len)?;
    let mut out = String::with_capacity(byte_len * 2);
    for b in bytes {
        out.push_str(&format!("{:02x}", b));
    }
    Ok(out)
}

// =========================================================================
// Registration into Aether Runtime
// =========================================================================

pub fn register_crypto_module(globals: &mut HashMap<String, Value>) {
    let mut crypto_module = HashMap::new();

    crypto_module.insert(
        "sha256".to_string(),
        Value::Native("Crypto.sha256".into(), |args| {
            if args.is_empty() {
                return Err("Crypto.sha256(data) expects data argument".into());
            }
            let s = format!("{}", args[0]);
            Ok(Value::string(sha256(s.as_bytes())))
        }),
    );

    crypto_module.insert(
        "sha1".to_string(),
        Value::Native("Crypto.sha1".into(), |args| {
            if args.is_empty() {
                return Err("Crypto.sha1(data) expects data argument".into());
            }
            let s = format!("{}", args[0]);
            Ok(Value::string(sha1(s.as_bytes())))
        }),
    );

    crypto_module.insert(
        "sec_websocket_accept".to_string(),
        Value::Native("Crypto.sec_websocket_accept".into(), |args| {
            if args.is_empty() {
                return Err("Crypto.sec_websocket_accept(key) expects key argument".into());
            }
            let s = format!("{}", args[0]);
            Ok(Value::string(sec_websocket_accept(&s)))
        }),
    );

    crypto_module.insert(
        "md5".to_string(),
        Value::Native("Crypto.md5".into(), |args| {
            if args.is_empty() {
                return Err("Crypto.md5(data) expects data argument".into());
            }
            let s = format!("{}", args[0]);
            Ok(Value::string(md5(s.as_bytes())))
        }),
    );

    crypto_module.insert(
        "base64_encode".to_string(),
        Value::Native("Crypto.base64_encode".into(), |args| {
            if args.is_empty() {
                return Err("Crypto.base64_encode(data) expects data argument".into());
            }
            let s = format!("{}", args[0]);
            Ok(Value::string(base64_encode(s.as_bytes())))
        }),
    );

    crypto_module.insert(
        "base64_decode".to_string(),
        Value::Native("Crypto.base64_decode".into(), |args| {
            if args.is_empty() {
                return Err("Crypto.base64_decode(data) expects data string".into());
            }
            let s = format!("{}", args[0]);
            let decoded = base64_decode(&s)?;
            let text =
                String::from_utf8(decoded).map_err(|e| format!("UTF-8 decode error: {}", e))?;
            Ok(Value::string(text))
        }),
    );

    crypto_module.insert(
        "hmac_sha256".to_string(),
        Value::Native("Crypto.hmac_sha256".into(), |args| {
            if args.len() < 2 {
                return Err("Crypto.hmac_sha256(key, message) expects 2 arguments".into());
            }
            let key = format!("{}", args[0]);
            let msg = format!("{}", args[1]);
            Ok(Value::string(hmac_sha256(key.as_bytes(), msg.as_bytes())))
        }),
    );

    crypto_module.insert(
        "constant_time_eq".to_string(),
        Value::Native("Crypto.constant_time_eq".into(), |args| {
            if args.len() < 2 {
                return Err("Crypto.constant_time_eq(a, b) expects 2 arguments".into());
            }
            let a = format!("{}", args[0]);
            let b = format!("{}", args[1]);
            Ok(Value::Bool(constant_time_eq(a.as_bytes(), b.as_bytes())))
        }),
    );

    crypto_module.insert("pbkdf2".to_string(), Value::Native("Crypto.pbkdf2".into(), |args| {
        if args.len() < 2 { return Err("Crypto.pbkdf2(password, salt, [iterations], [dk_len]) expects at least 2 arguments".into()); }
        let password = format!("{}", args[0]);
        let salt = format!("{}", args[1]);
        let iterations = if args.len() > 2 {
            match args[2] { Value::Int(i) => i.max(1) as u32, _ => 10_000 }
        } else { 10_000 };
        let dk_len = if args.len() > 3 {
            match args[3] { Value::Int(i) => i.max(1) as usize, _ => 32 }
        } else { 32 };
        let dk = pbkdf2_hmac_sha256(password.as_bytes(), salt.as_bytes(), iterations, dk_len);
        let mut hex = String::with_capacity(dk.len() * 2);
        for b in dk {
            hex.push_str(&format!("{:02x}", b));
        }
        Ok(Value::string(hex))
    }));

    crypto_module.insert("encrypt_aead".to_string(), Value::Native("Crypto.encrypt_aead".into(), |args| {
        if args.len() < 3 { return Err("Crypto.encrypt_aead(key, nonce, plaintext, [aad]) expects at least 3 arguments".into()); }
        let key = format!("{}", args[0]);
        let nonce = format!("{}", args[1]);
        let plaintext = format!("{}", args[2]);
        let aad = if args.len() > 3 { format!("{}", args[3]) } else { String::new() };
        Ok(Value::string(encrypt_aead(&key, &nonce, plaintext.as_bytes(), aad.as_bytes())))
    }));

    crypto_module.insert("decrypt_aead".to_string(), Value::Native("Crypto.decrypt_aead".into(), |args| {
        if args.len() < 3 { return Err("Crypto.decrypt_aead(key, nonce, ciphertext, [aad]) expects at least 3 arguments".into()); }
        let key = format!("{}", args[0]);
        let nonce = format!("{}", args[1]);
        let ct = format!("{}", args[2]);
        let aad = if args.len() > 3 { format!("{}", args[3]) } else { String::new() };
        let plain_bytes = decrypt_aead(&key, &nonce, &ct, aad.as_bytes())?;
        let plain_str = String::from_utf8(plain_bytes).map_err(|e| format!("UTF-8 decode error: {}", e))?;
        Ok(Value::string(plain_str))
    }));

    crypto_module.insert(
        "random_hex".to_string(),
        Value::Native("Crypto.random_hex".into(), |args| {
            let len = if !args.is_empty() {
                match args[0] {
                    Value::Int(i) => i.clamp(1, 4096) as usize,
                    _ => 32,
                }
            } else {
                32
            };
            Ok(Value::string(random_hex(len)?))
        }),
    );

    globals.insert("Crypto".to_string(), Value::map(crypto_module));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn unhex(s: &str) -> Vec<u8> {
        (0..s.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
            .collect()
    }

    fn hex(bytes: &[u8]) -> String {
        bytes.iter().map(|b| format!("{:02x}", b)).collect()
    }

    /// RFC 8439 Appendix A.5 AEAD test vector.
    #[test]
    fn rfc8439_a5_chacha20_poly1305_vector() {
        let plaintext = b"Ladies and Gentlemen of the class of '99: If I could offer you only one tip for the future, sunscreen would be it.";
        let aad = unhex("50515253c0c1c2c3c4c5c6c7");
        let key_vec = unhex("808182838485868788898a8b8c8d8e8f909192939495969798999a9b9c9d9e9f");
        let nonce_vec = unhex("070000004041424344454647");
        let mut key = [0u8; 32];
        key.copy_from_slice(&key_vec);
        let mut nonce = [0u8; 12];
        nonce.copy_from_slice(&nonce_vec);

        let (ciphertext, tag) = chacha20_poly1305_encrypt(&key, &nonce, plaintext, &aad);
        assert_eq!(
            hex(&ciphertext),
            "d31a8d34648e60db7b86afbc53ef7ec2a4aded51296e08fea9e2b5a736ee62d63dbea45e8ca9671282fafb69da92728b1a71de0a9e060b2905d6a5b67ecd3b3692ddbd7f2d778b8c9803aee328091b58fab324e4fad675945585808b4831d7bc3ff4def08e4b7a9de576d26586cec64b6116"
        );
        assert_eq!(hex(&tag), "1ae10b594f09e26a7e902ecbd0600691");

        let decrypted = chacha20_poly1305_decrypt(&key, &nonce, &ciphertext, &aad, &tag).unwrap();
        assert_eq!(decrypted, plaintext);

        // Wrong AAD must fail authentication.
        assert!(chacha20_poly1305_decrypt(&key, &nonce, &ciphertext, b"wrong", &tag).is_err());
    }

    /// RFC 8439 §2.5.2 Poly1305 one-time-auth example.
    #[test]
    fn rfc8439_poly1305_example() {
        let key_vec = unhex("85d6be7857556d337f4452fe42d506a80103808afb0db2fd4abff6af4149f51b");
        let mut key = [0u8; 32];
        key.copy_from_slice(&key_vec);
        let tag = poly1305_mac(&key, b"Cryptographic Forum Research Group");
        assert_eq!(hex(&tag), "a8061dc1305136c6c22b8baf0c0127a9");
    }

    #[test]
    fn aead_string_api_roundtrip_and_tamper() {
        let token = encrypt_aead("key-material", "unique-nonce-1", b"hello aether", b"hdr");
        // base64(ciphertext || 16-byte tag)
        assert_eq!(
            base64_decode(&token).unwrap().len(),
            b"hello aether".len() + 16
        );
        assert_eq!(
            decrypt_aead("key-material", "unique-nonce-1", &token, b"hdr").unwrap(),
            b"hello aether"
        );
        // Wrong key, nonce, or AAD all fail.
        assert!(decrypt_aead("other-key", "unique-nonce-1", &token, b"hdr").is_err());
        assert!(decrypt_aead("key-material", "unique-nonce-2", &token, b"hdr").is_err());
        assert!(decrypt_aead("key-material", "unique-nonce-1", &token, b"bad").is_err());
        // Empty plaintext / empty AAD roundtrip.
        let empty = encrypt_aead("k", "n", b"", b"");
        assert_eq!(decrypt_aead("k", "n", &empty, b"").unwrap(), b"");
        // Truncated payload fails cleanly.
        assert!(decrypt_aead("k", "n", &base64_encode(b"short"), b"").is_err());
    }
}
