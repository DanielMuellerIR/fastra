//! RFC 8032, nur Prüfung. Alle verarbeiteten Werte sind öffentlich.
//! 5 Radix-2^51-Glieder halten die Feldprodukte innerhalb von u128.

const MASK: u64 = (1 << 51) - 1;
const PRIME: [u64; 5] = [MASK - 18, MASK, MASK, MASK, MASK];
const ORDER: [u8; 32] = [
    0xed, 0xd3, 0xf5, 0x5c, 0x1a, 0x63, 0x12, 0x58, 0xd6, 0x9c, 0xf7, 0xa2, 0xde, 0xf9, 0xde, 0x14,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0x10,
];
const D: Fe = Fe([
    929955233495203,
    466365720129213,
    1662059464998953,
    2033849074728123,
    1442794654840575,
]);
const SQRT_M1: Fe = Fe([
    1718705420411056,
    234908883556509,
    2233514472574048,
    2117202627021982,
    765476049583133,
]);
const BASE: [u8; 32] = [
    0x58, 0x66, 0x66, 0x66, 0x66, 0x66, 0x66, 0x66, 0x66, 0x66, 0x66, 0x66, 0x66, 0x66, 0x66, 0x66,
    0x66, 0x66, 0x66, 0x66, 0x66, 0x66, 0x66, 0x66, 0x66, 0x66, 0x66, 0x66, 0x66, 0x66, 0x66, 0x66,
];

#[derive(Clone, Copy, PartialEq, Eq)]
struct Fe([u64; 5]);

impl Fe {
    const ZERO: Self = Self([0; 5]);
    const ONE: Self = Self([1, 0, 0, 0, 0]);

    fn reduce(mut limbs: [u128; 5]) -> Self {
        loop {
            for index in 0..4 {
                limbs[index + 1] += limbs[index] >> 51;
                limbs[index] &= u128::from(MASK);
            }
            let carry = limbs[4] >> 51;
            if carry == 0 {
                break;
            }
            limbs[4] &= u128::from(MASK);
            limbs[0] += 19 * carry;
        }
        let mut limbs = limbs.map(|value| value as u64);
        // Mit bereits normalisierten Gliedern ist p nur am oberen Rand erreichbar.
        if limbs[1..] == PRIME[1..] && limbs[0] >= PRIME[0] {
            limbs[0] -= PRIME[0];
            limbs[1..].fill(0);
        }
        Self(limbs)
    }

    fn from_y(bytes: &[u8; 32]) -> Option<Self> {
        let mut limbs = [0; 5];
        for bit in 0..255 {
            limbs[bit / 51] |= u64::from((bytes[bit / 8] >> (bit % 8)) & 1) << (bit % 51);
        }
        (limbs.iter().rev().cmp(PRIME.iter().rev()).is_lt()).then_some(Self(limbs))
    }

    fn add(self, right: Self) -> Self {
        Self::reduce(std::array::from_fn(|index| {
            u128::from(self.0[index] + right.0[index])
        }))
    }

    fn sub(self, right: Self) -> Self {
        Self::reduce(std::array::from_fn(|index| {
            u128::from(self.0[index] + 2 * PRIME[index] - right.0[index])
        }))
    }

    fn mul(self, right: Self) -> Self {
        let mut output = [0u128; 5];
        for (i, left) in self.0.into_iter().enumerate() {
            for (j, right) in right.0.into_iter().enumerate() {
                let product = u128::from(left) * u128::from(right);
                output[(i + j) % 5] += if i + j >= 5 { product * 19 } else { product };
            }
        }
        Self::reduce(output)
    }

    fn pow(self, bits: usize, bit_is_set: impl Fn(usize) -> bool) -> Self {
        let mut result = Self::ONE;
        for bit in (0..bits).rev() {
            result = result.mul(result);
            if bit_is_set(bit) {
                result = result.mul(self);
            }
        }
        result
    }

    fn inverse(self) -> Self {
        // p - 2 = 2^255 - 21
        self.pow(255, |bit| bit >= 8 || 0xeb & (1u8 << bit) != 0)
    }
}

#[derive(Clone, Copy)]
struct Point {
    x: Fe,
    y: Fe,
    z: Fe,
    t: Fe,
}

impl Point {
    const ID: Self = Self {
        x: Fe::ZERO,
        y: Fe::ONE,
        z: Fe::ONE,
        t: Fe::ZERO,
    };

    fn decode(bytes: &[u8; 32]) -> Option<Self> {
        let y = Fe::from_y(bytes)?;
        let sign = u64::from(bytes[31] >> 7);
        let y_squared = y.mul(y);
        let denominator = D.mul(y_squared).add(Fe::ONE);
        if denominator == Fe::ZERO {
            return None;
        }
        let x_squared = y_squared.sub(Fe::ONE).mul(denominator.inverse());
        // (p + 3) / 8 = 2^252 - 2
        let mut x = x_squared.pow(252, |bit| bit != 0);
        if x.mul(x) != x_squared {
            x = x.mul(SQRT_M1);
        }
        if x.mul(x) != x_squared || (x == Fe::ZERO && sign != 0) {
            return None;
        }
        if x.0[0] & 1 != sign {
            x = Fe::ZERO.sub(x);
        }
        Some(Self {
            x,
            y,
            z: Fe::ONE,
            t: x.mul(y),
        })
    }

    fn add(self, right: Self) -> Self {
        // Vollständige Additionsformel in erweiterten Edwards-Koordinaten.
        let a = self.y.sub(self.x).mul(right.y.sub(right.x));
        let b = self.y.add(self.x).mul(right.y.add(right.x));
        let c = self.t.mul(right.t).mul(D.add(D));
        let d = self.z.mul(right.z);
        let d = d.add(d);
        let e = b.sub(a);
        let f = d.sub(c);
        let g = d.add(c);
        let h = b.add(a);
        Self {
            x: e.mul(f),
            y: g.mul(h),
            z: f.mul(g),
            t: e.mul(h),
        }
    }

    fn mul(self, scalar: &[u8]) -> Self {
        let mut result = Self::ID;
        let mut power = self;
        for &byte in scalar {
            for bit in 0..8 {
                if byte & (1 << bit) != 0 {
                    result = result.add(power);
                }
                power = power.add(power);
            }
        }
        result
    }

    fn equals(self, right: Self) -> bool {
        self.x.mul(right.z) == right.x.mul(self.z) && self.y.mul(right.z) == right.y.mul(self.z)
    }
}

pub(super) fn verify_challenge(
    public: &[u8; 32],
    signature: &[u8; 64],
    challenge: &[u8; 64],
) -> bool {
    let (encoded_r, scalar) = signature.split_at(32);
    if !scalar.iter().rev().cmp(ORDER.iter().rev()).is_lt() {
        return false;
    }
    let Some(key) = Point::decode(public) else {
        return false;
    };
    let Some(r) = Point::decode(encoded_r.try_into().unwrap()) else {
        return false;
    };
    if key.equals(Point::ID) || !key.mul(&ORDER).equals(Point::ID) {
        return false;
    }
    let base = Point::decode(&BASE).expect("RFC 8032 base point");
    // A hat Primordnung, daher wirkt die Reduktion des 512-Bit-Hashs
    // implizit. Die strikte Gleichung bindet R an dieselbe Untergruppe.
    base.mul(scalar).equals(r.add(key.mul(challenge)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hex<const N: usize>(text: &str) -> [u8; N] {
        assert_eq!(text.len(), N * 2);
        std::array::from_fn(|index| {
            u8::from_str_radix(&text[index * 2..index * 2 + 2], 16).unwrap()
        })
    }

    #[test]
    fn rfc8032_and_invalid_signatures() {
        // SHA-512(R || A || M) für die ersten drei Ed25519-Beispiele aus RFC 8032.
        for (key, signature, challenge) in [
            ("d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a", "e5564300c360ac729086e2cc806e828a84877f1eb8e5d974d873e065224901555fb8821590a33bacc61e39701cf9b46bd25bf5f0595bbe24655141438e7a100b", "2771062b6b536fe7ffbdda0320c3827b035df10d284df3f08222f04dbca7a4c20ef15bdc988a22c7207411377c33f2ac09b1e86a046234283768ee7ba03c0e9f"),
            ("3d4017c3e843895a92b70aa74d1b7ebc9c982ccf2ec4968cc0cd55f12af4660c", "92a009a9f0d4cab8720e820b5f642540a2b27b5416503f8fb3762223ebdb69da085ac1e43e15996e458f3613d0f11d8c387b2eaeb4302aeeb00d291612bb0c00", "a271df0d2b0d03bd17b4ed9a4b6afddf2e73287fd630f1a137d87ce873a591cc31b6dd852a98b5dd1226fe993d8228278ceba21f80b8fc95986a70d71edf3faf"),
            ("fc51cd8e6218a1a38da47ed00230f0580816ed13ba3303ac5deb911548908025", "6291d657deec24024827e69c3abe01a30ce548a284743a445e3680d7db5ac3ac18ff9b538d16f290ae67f760984dc6594a7c15e9716ed28dc027beceea1ec40a", "09bfb4ff1993f38f2ef65699934a8b64c0325867f858059b95bca199f78dc09e544857aeb4abddc6e35660da2867ab5963135ffef60d242dbfce0a85fbc362bf"),
        ] {
            let key = hex(key);
            let mut signature = hex(signature);
            let mut challenge = hex(challenge);
            assert!(verify_challenge(&key, &signature, &challenge));
            assert!(!verify_challenge(&[1; 32], &signature, &challenge));
            challenge[0] ^= 1;
            assert!(!verify_challenge(&key, &signature, &challenge));
            challenge[0] ^= 1;
            signature[32..].copy_from_slice(&ORDER);
            assert!(!verify_challenge(&key, &signature, &challenge));
        }
    }

    #[test]
    fn rejects_nonidentity_small_order_public_keys() {
        let order_four = [0; 32];
        assert!(!Point::decode(&order_four).unwrap().equals(Point::ID));
        let mut signature = [0; 64];
        signature[0] = 1;
        assert!(!verify_challenge(&order_four, &signature, &[0; 64]));
    }

    #[test]
    fn noncanonical_points_and_identity_public_key_are_rejected() {
        let mut noncanonical = [0xff; 32];
        noncanonical[0] = 0xed;
        noncanonical[31] = 0x7f;
        assert!(Point::decode(&noncanonical).is_none());
        let mut identity = [0; 32];
        identity[0] = 1;
        assert!(!verify_challenge(&identity, &[0; 64], &[0; 64]));
        identity[31] = 0x80;
        assert!(Point::decode(&identity).is_none());
    }
}
