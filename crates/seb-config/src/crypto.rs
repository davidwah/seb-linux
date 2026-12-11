//! Primitif kriptografi & dekompresi standar (pure Rust `std`) untuk format `.seb`:
//! - SHA-256, HMAC-SHA256, SHA-1, PBKDF2-HMAC-SHA1
//! - AES-256-CBC (RNCryptor v3 untuk `pwdd`)
//! - Gzip / Zlib DEFLATE (stored & fixed/dynamic Huffman)

const SHA256_K: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

pub fn sha256(data: &[u8]) -> [u8; 32] {
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a,
        0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
    ];
    let mut padded = data.to_vec();
    let bit_len = (data.len() as u64).wrapping_mul(8);
    padded.push(0x80);
    while (padded.len() % 64) != 56 {
        padded.push(0);
    }
    padded.extend_from_slice(&bit_len.to_be_bytes());

    for chunk in padded.chunks_exact(64) {
        let mut w = [0u32; 64];
        for (i, word) in chunk.chunks_exact(4).enumerate() {
            w[i] = u32::from_be_bytes([word[0], word[1], word[2], word[3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = hh.wrapping_add(s1).wrapping_add(ch).wrapping_add(SHA256_K[i]).wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);

            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }
        let vars = [a, b, c, d, e, f, g, hh];
        for (hv, v) in h.iter_mut().zip(vars.iter()) {
            *hv = hv.wrapping_add(*v);
        }
    }
    let mut out = [0u8; 32];
    for (i, hv) in h.iter().enumerate() {
        out[i * 4..(i + 1) * 4].copy_from_slice(&hv.to_be_bytes());
    }
    out
}

pub fn sha256_hex(data: &[u8]) -> String {
    sha256(data).iter().map(|b| format!("{b:02x}")).collect()
}

pub fn hmac_sha256(key: &[u8], data: &[u8]) -> [u8; 32] {
    let mut k_block = [0u8; 64];
    if key.len() > 64 {
        k_block[..32].copy_from_slice(&sha256(key));
    } else {
        k_block[..key.len()].copy_from_slice(key);
    }
    let mut o_pad = [0x5cu8; 64];
    let mut i_pad = [0x36u8; 64];
    for i in 0..64 {
        o_pad[i] ^= k_block[i];
        i_pad[i] ^= k_block[i];
    }
    let mut inner = Vec::with_capacity(64 + data.len());
    inner.extend_from_slice(&i_pad);
    inner.extend_from_slice(data);
    let inner_hash = sha256(&inner);

    let mut outer = Vec::with_capacity(64 + 32);
    outer.extend_from_slice(&o_pad);
    outer.extend_from_slice(&inner_hash);
    sha256(&outer)
}

fn sha1(data: &[u8]) -> [u8; 20] {
    let mut h: [u32; 5] = [0x67452301, 0xEFCDAB89, 0x98BADCFE, 0x10325476, 0xC3D2E1F0];
    let mut padded = data.to_vec();
    let bit_len = (data.len() as u64).wrapping_mul(8);
    padded.push(0x80);
    while (padded.len() % 64) != 56 {
        padded.push(0);
    }
    padded.extend_from_slice(&bit_len.to_be_bytes());

    for chunk in padded.chunks_exact(64) {
        let mut w = [0u32; 80];
        for (i, word) in chunk.chunks_exact(4).enumerate() {
            w[i] = u32::from_be_bytes([word[0], word[1], word[2], word[3]]);
        }
        for i in 16..80 {
            w[i] = (w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16]).rotate_left(1);
        }
        let [mut a, mut b, mut c, mut d, mut e] = h;
        for i in 0..80 {
            let (f, k) = match i {
                0..=19 => ((b & c) | ((!b) & d), 0x5A827999u32),
                20..=39 => (b ^ c ^ d, 0x6ED9EBA1u32),
                40..=59 => ((b & c) | (b & d) | (c & d), 0x8F1BBCDCu32),
                _ => (b ^ c ^ d, 0xCA62C1D6u32),
            };
            let temp = a
                .rotate_left(5)
                .wrapping_add(f)
                .wrapping_add(e)
                .wrapping_add(k)
                .wrapping_add(w[i]);
            e = d;
            d = c;
            c = b.rotate_left(30);
            b = a;
            a = temp;
        }
        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
    }
    let mut out = [0u8; 20];
    for (i, hv) in h.iter().enumerate() {
        out[i * 4..(i + 1) * 4].copy_from_slice(&hv.to_be_bytes());
    }
    out
}

fn hmac_sha1(key: &[u8], data: &[u8]) -> [u8; 20] {
    let mut k_block = [0u8; 64];
    if key.len() > 64 {
        k_block[..20].copy_from_slice(&sha1(key));
    } else {
        k_block[..key.len()].copy_from_slice(key);
    }
    let mut o_pad = [0x5cu8; 64];
    let mut i_pad = [0x36u8; 64];
    for i in 0..64 {
        o_pad[i] ^= k_block[i];
        i_pad[i] ^= k_block[i];
    }
    let mut inner = Vec::with_capacity(64 + data.len());
    inner.extend_from_slice(&i_pad);
    inner.extend_from_slice(data);
    let inner_hash = sha1(&inner);

    let mut outer = Vec::with_capacity(64 + 20);
    outer.extend_from_slice(&o_pad);
    outer.extend_from_slice(&inner_hash);
    sha1(&outer)
}

pub fn pbkdf2_hmac_sha1(password: &[u8], salt: &[u8], iterations: u32, dk_len: usize) -> Vec<u8> {
    let mut dk = Vec::with_capacity(dk_len);
    let mut block_index = 1u32;
    while dk.len() < dk_len {
        let mut msg = Vec::with_capacity(salt.len() + 4);
        msg.extend_from_slice(salt);
        msg.extend_from_slice(&block_index.to_be_bytes());
        let mut u = hmac_sha1(password, &msg);
        let mut t = u;
        for _ in 1..iterations {
            u = hmac_sha1(password, &u);
            for (tb, ub) in t.iter_mut().zip(u.iter()) {
                *tb ^= *ub;
            }
        }
        dk.extend_from_slice(&t);
        block_index += 1;
    }
    dk.truncate(dk_len);
    dk
}

// --- AES-256-CBC ---

const SBOX: [u8; 256] = [
    0x63,0x7c,0x77,0x7b,0xf2,0x6b,0x6f,0xc5,0x30,0x01,0x67,0x2b,0xfe,0xd7,0xab,0x76,
    0xca,0x82,0xc9,0x7d,0xfa,0x59,0x47,0xf0,0xad,0xd4,0xa2,0xaf,0x9c,0xa4,0x72,0xc0,
    0xb7,0xfd,0x93,0x26,0x36,0x3f,0xf7,0xcc,0x34,0xa5,0xe5,0xf1,0x71,0xd8,0x31,0x15,
    0x04,0xc7,0x23,0xc3,0x18,0x96,0x05,0x9a,0x07,0x12,0x80,0xe2,0xeb,0x27,0xb2,0x75,
    0x09,0x83,0x2c,0x1a,0x1b,0x6e,0x5a,0xa0,0x52,0x3b,0xd6,0xb3,0x29,0xe3,0x2f,0x84,
    0x53,0xd1,0x00,0xed,0x20,0xfc,0xb1,0x5b,0x6a,0xcb,0xbe,0x39,0x4a,0x4c,0x58,0xcf,
    0xd0,0xef,0xaa,0xfb,0x43,0x4d,0x33,0x85,0x45,0xf9,0x02,0x7f,0x50,0x3c,0x9f,0xa8,
    0x51,0xa3,0x40,0x8f,0x92,0x9d,0x38,0xf5,0xbc,0xb6,0xda,0x21,0x10,0xff,0xf3,0xd2,
    0xcd,0x0c,0x13,0xec,0x5f,0x97,0x44,0x17,0xc4,0xa7,0x7e,0x3d,0x64,0x5d,0x19,0x73,
    0x60,0x81,0x4f,0xdc,0x22,0x2a,0x90,0x88,0x46,0xee,0xb8,0x14,0xde,0x5e,0x0b,0xdb,
    0xe0,0x32,0x3a,0x0a,0x49,0x06,0x24,0x5c,0xc2,0xd3,0xac,0x62,0x91,0x95,0xe4,0x79,
    0xe7,0xc8,0x37,0x6d,0x8d,0xd5,0x4e,0xa9,0x6c,0x56,0xf4,0xea,0x65,0x7a,0xae,0x08,
    0xba,0x78,0x25,0x2e,0x1c,0xa6,0xb4,0xc6,0xe8,0xdd,0x74,0x1f,0x4b,0xbd,0x8b,0x8a,
    0x70,0x3e,0xb5,0x66,0x48,0x03,0xf6,0x0e,0x61,0x35,0x57,0xb9,0x86,0xc1,0x1d,0x9e,
    0xe1,0xf8,0x98,0x11,0x69,0xd9,0x8e,0x94,0x9b,0x1e,0x87,0xe9,0xce,0x55,0x28,0xdf,
    0x8c,0xa1,0x89,0x0d,0xbf,0xe6,0x42,0x68,0x41,0x99,0x2d,0x0f,0xb0,0x54,0xbb,0x16,
];

const INV_SBOX: [u8; 256] = [
    0x52,0x09,0x6a,0xd5,0x30,0x36,0xa5,0x38,0xbf,0x40,0xa3,0x9e,0x81,0xf3,0xd7,0xfb,
    0x7c,0xe3,0x39,0x82,0x9b,0x2f,0xff,0x87,0x34,0x8e,0x43,0x44,0xc4,0xde,0xe9,0xcb,
    0x54,0x7b,0x94,0x32,0xa6,0xc2,0x23,0x3d,0xee,0x4c,0x95,0x0b,0x42,0xfa,0xc3,0x4e,
    0x08,0x2e,0xa1,0x66,0x28,0xd9,0x24,0xb2,0x76,0x5b,0xa2,0x49,0x6d,0x8b,0xd1,0x25,
    0x72,0xf8,0xf6,0x64,0x86,0x68,0x98,0x16,0xd4,0xa4,0x5c,0xcc,0x5d,0x65,0xb6,0x92,
    0x6c,0x70,0x48,0x50,0xfd,0xed,0xb9,0xda,0x5e,0x15,0x46,0x57,0xa7,0x8d,0x9d,0x84,
    0x90,0xd8,0xab,0x00,0x8c,0xbc,0xd3,0x0a,0xf7,0xe4,0x58,0x05,0xb8,0xb3,0x45,0x06,
    0xd0,0x2c,0x1e,0x8f,0xca,0x3f,0x0f,0x02,0xc1,0xaf,0xbd,0x03,0x01,0x13,0x8a,0x6b,
    0x3a,0x91,0x11,0x41,0x4f,0x67,0xdc,0xea,0x97,0xf2,0xcf,0xce,0xf0,0xb4,0xe6,0x73,
    0x96,0xac,0x74,0x22,0xe7,0xad,0x35,0x85,0xe2,0xf9,0x37,0xe8,0x1c,0x75,0xdf,0x6e,
    0x47,0xf1,0x1a,0x71,0x1d,0x29,0xc5,0x89,0x6f,0xb7,0x62,0x0e,0xaa,0x18,0xbe,0x1b,
    0xfc,0x56,0x3e,0x4b,0xc6,0xd2,0x79,0x20,0x9a,0xdb,0xc0,0xfe,0x78,0xcd,0x5a,0xf4,
    0x1f,0xdd,0xa8,0x33,0x88,0x07,0xc7,0x31,0xb1,0x12,0x10,0x59,0x27,0x80,0xec,0x5f,
    0x60,0x51,0x7f,0xa9,0x19,0xb5,0x4a,0x0d,0x2d,0xe5,0x7a,0x9f,0x93,0xc9,0x9c,0xef,
    0xa0,0xe0,0x3b,0x4d,0xae,0x2a,0xf5,0xb0,0xc8,0xeb,0xbb,0x3c,0x83,0x53,0x99,0x61,
    0x17,0x2b,0x04,0x7e,0xba,0x77,0xd6,0x26,0xe1,0x69,0x14,0x63,0x55,0x21,0x0c,0x7d,
];

const RCON: [u8; 8] = [0x01, 0x02, 0x04, 0x08, 0x10, 0x20, 0x40, 0x80];

fn aes256_key_expansion(key: &[u8; 32]) -> [[u8; 16]; 15] {
    let mut w = [0u8; 240];
    w[..32].copy_from_slice(key);
    let mut i = 8;
    while i < 60 {
        let mut temp = [w[(i - 1) * 4], w[(i - 1) * 4 + 1], w[(i - 1) * 4 + 2], w[(i - 1) * 4 + 3]];
        if i % 8 == 0 {
            temp.rotate_left(1);
            for b in &mut temp {
                *b = SBOX[*b as usize];
            }
            temp[0] ^= RCON[i / 8 - 1];
        } else if i % 8 == 4 {
            for b in &mut temp {
                *b = SBOX[*b as usize];
            }
        }
        for j in 0..4 {
            w[i * 4 + j] = w[(i - 8) * 4 + j] ^ temp[j];
        }
        i += 1;
    }
    let mut rk = [[0u8; 16]; 15];
    for (r, slot) in rk.iter_mut().enumerate() {
        slot.copy_from_slice(&w[r * 16..(r + 1) * 16]);
    }
    rk
}

#[inline]
fn xtime(a: u8) -> u8 {
    (a << 1) ^ (((a >> 7) & 1) * 0x1b)
}

#[inline]
fn gmul(mut a: u8, mut b: u8) -> u8 {
    let mut p = 0u8;
    for _ in 0..8 {
        if (b & 1) != 0 {
            p ^= a;
        }
        a = xtime(a);
        b >>= 1;
    }
    p
}

fn aes256_encrypt_block(block: &[u8; 16], rk: &[[u8; 16]; 15]) -> [u8; 16] {
    let mut s = *block;
    for i in 0..16 { s[i] ^= rk[0][i]; }
    for round in 1..15 {
        for b in &mut s { *b = SBOX[*b as usize]; }
        let t = s;
        // ShiftRows (column-major)
        s[1] = t[5]; s[5] = t[9]; s[9] = t[13]; s[13] = t[1];
        s[2] = t[10]; s[6] = t[14]; s[10] = t[2]; s[14] = t[6];
        s[3] = t[15]; s[7] = t[3]; s[11] = t[7]; s[15] = t[11];
        if round < 14 {
            for c in 0..4 {
                let idx = c * 4;
                let (a0, a1, a2, a3) = (s[idx], s[idx + 1], s[idx + 2], s[idx + 3]);
                s[idx] = gmul(a0, 2) ^ gmul(a1, 3) ^ a2 ^ a3;
                s[idx + 1] = a0 ^ gmul(a1, 2) ^ gmul(a2, 3) ^ a3;
                s[idx + 2] = a0 ^ a1 ^ gmul(a2, 2) ^ gmul(a3, 3);
                s[idx + 3] = gmul(a0, 3) ^ a1 ^ a2 ^ gmul(a3, 2);
            }
        }
        for i in 0..16 { s[i] ^= rk[round][i]; }
    }
    s
}

fn aes256_decrypt_block(block: &[u8; 16], rk: &[[u8; 16]; 15]) -> [u8; 16] {
    let mut s = *block;
    for i in 0..16 { s[i] ^= rk[14][i]; }
    for round in (0..14).rev() {
        let t = s;
        // InvShiftRows
        s[1] = t[13]; s[5] = t[1]; s[9] = t[5]; s[13] = t[9];
        s[2] = t[10]; s[6] = t[14]; s[10] = t[2]; s[14] = t[6];
        s[3] = t[7]; s[7] = t[11]; s[11] = t[15]; s[15] = t[3];
        for b in &mut s { *b = INV_SBOX[*b as usize]; }
        for i in 0..16 { s[i] ^= rk[round][i]; }
        if round > 0 {
            for c in 0..4 {
                let idx = c * 4;
                let (a0, a1, a2, a3) = (s[idx], s[idx + 1], s[idx + 2], s[idx + 3]);
                s[idx] = gmul(a0, 0x0e) ^ gmul(a1, 0x0b) ^ gmul(a2, 0x0d) ^ gmul(a3, 0x09);
                s[idx + 1] = gmul(a0, 0x09) ^ gmul(a1, 0x0e) ^ gmul(a2, 0x0b) ^ gmul(a3, 0x0d);
                s[idx + 2] = gmul(a0, 0x0d) ^ gmul(a1, 0x09) ^ gmul(a2, 0x0e) ^ gmul(a3, 0x0b);
                s[idx + 3] = gmul(a0, 0x0b) ^ gmul(a1, 0x0d) ^ gmul(a2, 0x09) ^ gmul(a3, 0x0e);
            }
        }
    }
    s
}

pub fn aes256_cbc_encrypt(key: &[u8; 32], iv: &[u8; 16], plaintext: &[u8]) -> Vec<u8> {
    let rk = aes256_key_expansion(key);
    let pad = 16 - (plaintext.len() % 16);
    let mut padded = Vec::with_capacity(plaintext.len() + pad);
    padded.extend_from_slice(plaintext);
    padded.resize(plaintext.len() + pad, pad as u8);

    let mut out = Vec::with_capacity(padded.len());
    let mut prev = *iv;
    for chunk in padded.chunks_exact(16) {
        let mut block = [0u8; 16];
        for i in 0..16 {
            block[i] = chunk[i] ^ prev[i];
        }
        let enc = aes256_encrypt_block(&block, &rk);
        out.extend_from_slice(&enc);
        prev = enc;
    }
    out
}

pub fn aes256_cbc_decrypt(key: &[u8; 32], iv: &[u8; 16], ciphertext: &[u8]) -> Result<Vec<u8>, String> {
    if ciphertext.is_empty() || ciphertext.len() % 16 != 0 {
        return Err("Panjang ciphertext AES-256-CBC tidak valid".to_string());
    }
    let rk = aes256_key_expansion(key);
    let mut out = Vec::with_capacity(ciphertext.len());
    let mut prev = *iv;
    for chunk in ciphertext.chunks_exact(16) {
        let mut cblock = [0u8; 16];
        cblock.copy_from_slice(chunk);
        let dec = aes256_decrypt_block(&cblock, &rk);
        for i in 0..16 {
            out.push(dec[i] ^ prev[i]);
        }
        prev = cblock;
    }
    let pad = *out.last().unwrap() as usize;
    if pad == 0 || pad > 16 || out.len() < pad || !out[out.len() - pad..].iter().all(|&b| b as usize == pad) {
        return Err("Padding PKCS#7 tidak valid".to_string());
    }
    out.truncate(out.len() - pad);
    Ok(out)
}

/// Dekripsi payload RNCryptor v3 (format standar `.seb` `pwdd`).
pub fn decrypt_rncryptor_v3(payload: &[u8], password: &str) -> Result<Vec<u8>, String> {
    // Header RNCryptor v3: version(1=3) + options(1=1) + enc_salt(8) + hmac_salt(8) + iv(16) + ... + hmac(32)
    if payload.len() < 34 + 32 {
        return Err("Payload RNCryptor terlalu pendek".to_string());
    }
    if payload[0] != 3 || payload[1] != 1 {
        return Err(format!("Versi/opsi RNCryptor tidak didukung: v{} opt {}", payload[0], payload[1]));
    }
    let enc_salt = &payload[2..10];
    let hmac_salt = &payload[10..18];
    let mut iv = [0u8; 16];
    iv.copy_from_slice(&payload[18..34]);
    let mac_offset = payload.len() - 32;
    let ciphertext = &payload[34..mac_offset];
    let expected_mac = &payload[mac_offset..];

    let hmac_key = pbkdf2_hmac_sha1(password.as_bytes(), hmac_salt, 10_000, 32);
    let computed_mac = hmac_sha256(&hmac_key, &payload[..mac_offset]);
    let mut diff = 0u8;
    for (a, b) in computed_mac.iter().zip(expected_mac.iter()) {
        diff |= a ^ b;
    }
    if diff != 0 {
        return Err("Password salah atau integritas HMAC gagal".to_string());
    }

    let enc_key_vec = pbkdf2_hmac_sha1(password.as_bytes(), enc_salt, 10_000, 32);
    let mut enc_key = [0u8; 32];
    enc_key.copy_from_slice(&enc_key_vec);
    aes256_cbc_decrypt(&enc_key, &iv, ciphertext)
}

/// Enkripsi payload RNCryptor v3 (digunakan untuk membuat fixture uji `.seb`).
pub fn encrypt_rncryptor_v3(plaintext: &[u8], password: &str, enc_salt: [u8; 8], hmac_salt: [u8; 8], iv: [u8; 16]) -> Vec<u8> {
    let enc_key_vec = pbkdf2_hmac_sha1(password.as_bytes(), &enc_salt, 10_000, 32);
    let mut enc_key = [0u8; 32];
    enc_key.copy_from_slice(&enc_key_vec);
    let ciphertext = aes256_cbc_encrypt(&enc_key, &iv, plaintext);

    let mut out = Vec::with_capacity(34 + ciphertext.len() + 32);
    out.push(3);
    out.push(1);
    out.extend_from_slice(&enc_salt);
    out.extend_from_slice(&hmac_salt);
    out.extend_from_slice(&iv);
    out.extend_from_slice(&ciphertext);

    let hmac_key = pbkdf2_hmac_sha1(password.as_bytes(), &hmac_salt, 10_000, 32);
    let mac = hmac_sha256(&hmac_key, &out);
    out.extend_from_slice(&mac);
    out
}

/// Dekompresi gzip (`1f 8b`) jika terkompresi, atau kembalikan apa adanya jika XML/teks biasa.
pub fn maybe_decompress_gzip(data: &[u8]) -> Result<Vec<u8>, String> {
    if data.len() >= 10 && data[0] == 0x1f && data[1] == 0x8b && data[2] == 0x08 {
        let flg = data[3];
        let mut pos = 10;
        if (flg & 0x04) != 0 {
            if pos + 2 > data.len() { return Err("Header FEXTRA gzip rusak".into()); }
            let xlen = u16::from_le_bytes([data[pos], data[pos + 1]]) as usize;
            pos += 2 + xlen;
        }
        if (flg & 0x08) != 0 {
            while pos < data.len() && data[pos] != 0 { pos += 1; }
            pos += 1;
        }
        if (flg & 0x10) != 0 {
            while pos < data.len() && data[pos] != 0 { pos += 1; }
            pos += 1;
        }
        if (flg & 0x02) != 0 {
            pos += 2;
        }
        if pos >= data.len() {
            return Err("Payload gzip terpotong".into());
        }
        inflate_deflate(&data[pos..])
    } else {
        Ok(data.to_vec())
    }
}

fn inflate_deflate(src: &[u8]) -> Result<Vec<u8>, String> {
    struct BitReader<'a> {
        data: &'a [u8],
        byte_pos: usize,
        bit_buf: u32,
        bit_cnt: u8,
    }
    impl<'a> BitReader<'a> {
        fn new(data: &'a [u8]) -> Self {
            Self { data, byte_pos: 0, bit_buf: 0, bit_cnt: 0 }
        }
        fn ensure(&mut self, n: u8) -> Result<(), String> {
            while self.bit_cnt < n {
                if self.byte_pos >= self.data.len() {
                    return Err("Akhir stream DEFLATE tak terduga".into());
                }
                self.bit_buf |= (self.data[self.byte_pos] as u32) << self.bit_cnt;
                self.byte_pos += 1;
                self.bit_cnt += 8;
            }
            Ok(())
        }
        fn read_bits(&mut self, n: u8) -> Result<u32, String> {
            if n == 0 { return Ok(0); }
            self.ensure(n)?;
            let val = self.bit_buf & ((1u32 << n) - 1);
            self.bit_buf >>= n;
            self.bit_cnt -= n;
            Ok(val)
        }
        fn align_byte(&mut self) {
            let drop = self.bit_cnt % 8;
            self.bit_buf >>= drop;
            self.bit_cnt -= drop;
        }
        fn read_u16_aligned(&mut self) -> Result<u16, String> {
            self.align_byte();
            let lo = self.read_bits(8)? as u8;
            let hi = self.read_bits(8)? as u8;
            Ok(u16::from_le_bytes([lo, hi]))
        }
    }

    struct HuffTree {
        counts: [u16; 16],
        symbols: Vec<u16>,
    }
    impl HuffTree {
        fn from_lengths(lengths: &[u8]) -> Result<Self, String> {
            let mut counts = [0u16; 16];
            for &len in lengths {
                if len > 15 { return Err("Panjang kode Huffman > 15".into()); }
                if len > 0 { counts[len as usize] += 1; }
            }
            let mut offsets = [0u16; 16];
            let mut total = 0u16;
            for bits in 1..=15 {
                offsets[bits] = total;
                total += counts[bits];
            }
            let mut symbols = vec![0u16; total as usize];
            for (sym, &len) in lengths.iter().enumerate() {
                if len > 0 {
                    let idx = offsets[len as usize] as usize;
                    offsets[len as usize] += 1;
                    symbols[idx] = sym as u16;
                }
            }
            Ok(Self { counts, symbols })
        }
        fn decode(&self, br: &mut BitReader<'_>) -> Result<u16, String> {
            let mut code = 0i32;
            let mut first = 0i32;
            let mut index = 0i32;
            for len in 1..=15 {
                code |= br.read_bits(1)? as i32;
                let count = self.counts[len] as i32;
                if code - count < first {
                    return Ok(self.symbols[(index + (code - first)) as usize]);
                }
                index += count;
                first += count;
                first <<= 1;
                code <<= 1;
            }
            Err("Kode Huffman DEFLATE tidak valid".into())
        }
    }

    const LEN_BASE: [u16; 29] = [
        3,4,5,6,7,8,9,10,11,13,15,17,19,23,27,31,35,43,51,59,67,83,99,115,131,163,195,227,258,
    ];
    const LEN_EXTRA: [u8; 29] = [
        0,0,0,0,0,0,0,0,1,1,1,1,2,2,2,2,3,3,3,3,4,4,4,4,5,5,5,5,0,
    ];
    const DIST_BASE: [u16; 30] = [
        1,2,3,4,5,7,9,13,17,25,33,49,65,97,129,193,257,385,513,769,1025,1537,2049,3073,4097,6145,8193,12289,16385,24577,
    ];
    const DIST_EXTRA: [u8; 30] = [
        0,0,0,0,1,1,2,2,3,3,4,4,5,5,6,6,7,7,8,8,9,9,10,10,11,11,12,12,13,13,
    ];
    const CL_ORDER: [usize; 19] = [16,17,18,0,8,7,9,6,10,5,11,4,12,3,13,2,14,1,15];

    let mut br = BitReader::new(src);
    let mut out = Vec::new();
    loop {
        let bfinal = br.read_bits(1)?;
        let btype = br.read_bits(2)?;
        match btype {
            0 => {
                let len = br.read_u16_aligned()? as usize;
                let nlen = br.read_u16_aligned()?;
                if (len as u16) != !nlen {
                    return Err("Panjang blok stored DEFLATE tidak cocok".into());
                }
                for _ in 0..len {
                    out.push(br.read_bits(8)? as u8);
                }
            }
            1 | 2 => {
                let (lit_tree, dist_tree) = if btype == 1 {
                    let mut ll = [0u8; 288];
                    ll[..144].fill(8);
                    ll[144..256].fill(9);
                    ll[256..280].fill(7);
                    ll[280..288].fill(8);
                    let dl = [5u8; 32];
                    (HuffTree::from_lengths(&ll)?, HuffTree::from_lengths(&dl)?)
                } else {
                    let hlit = br.read_bits(5)? as usize + 257;
                    let hdist = br.read_bits(5)? as usize + 1;
                    let hclen = br.read_bits(4)? as usize + 4;
                    let mut cl_lens = [0u8; 19];
                    for i in 0..hclen {
                        cl_lens[CL_ORDER[i]] = br.read_bits(3)? as u8;
                    }
                    let cl_tree = HuffTree::from_lengths(&cl_lens)?;
                    let mut lens = Vec::with_capacity(hlit + hdist);
                    while lens.len() < hlit + hdist {
                        let sym = cl_tree.decode(&mut br)?;
                        match sym {
                            0..=15 => lens.push(sym as u8),
                            16 => {
                                let prev = *lens.last().ok_or("Simbol repeat 16 tanpa nilai sebelumnya")?;
                                let rep = br.read_bits(2)? as usize + 3;
                                lens.resize(lens.len() + rep, prev);
                            }
                            17 => {
                                let rep = br.read_bits(3)? as usize + 3;
                                lens.resize(lens.len() + rep, 0);
                            }
                            18 => {
                                let rep = br.read_bits(7)? as usize + 11;
                                lens.resize(lens.len() + rep, 0);
                            }
                            _ => return Err("Simbol code-length tidak valid".into()),
                        }
                    }
                    (HuffTree::from_lengths(&lens[..hlit])?, HuffTree::from_lengths(&lens[hlit..])?)
                };

                loop {
                    let sym = lit_tree.decode(&mut br)?;
                    if sym < 256 {
                        out.push(sym as u8);
                    } else if sym == 256 {
                        break;
                    } else {
                        let lidx = (sym - 257) as usize;
                        if lidx >= LEN_BASE.len() { return Err("Simbol panjang DEFLATE tidak valid".into()); }
                        let length = LEN_BASE[lidx] as usize + br.read_bits(LEN_EXTRA[lidx])? as usize;
                        let dsym = dist_tree.decode(&mut br)? as usize;
                        if dsym >= DIST_BASE.len() { return Err("Simbol jarak DEFLATE tidak valid".into()); }
                        let dist = DIST_BASE[dsym] as usize + br.read_bits(DIST_EXTRA[dsym])? as usize;
                        if dist == 0 || dist > out.len() {
                            return Err("Back-reference DEFLATE di luar batas".into());
                        }
                        for _ in 0..length {
                            let b = out[out.len() - dist];
                            out.push(b);
                        }
                    }
                }
            }
            _ => return Err("BTYPE DEFLATE tidak valid (3)".into()),
        }
        if bfinal == 1 {
            break;
        }
    }
    Ok(out)
}
