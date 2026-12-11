//! Conversão determinística de OKLCH para sRGB em inteiros (D19).
//!
//! Toda entrada é expressa em milionésimos: `L` em `[0, 1_000_000]`, `C` em
//! `[0, 400_000]` e `H` em `[0, 360_000_000]`. Seno/cosseno usam simetria de
//! quadrante e Taylor em Q30; as matrizes `OKLab` são inteiras em Q30; a codificação
//! gama usa raiz 12ª inteira. Nenhum `f32`/`f64` aparece aqui, e o gerador
//! `tools/gen_oklch_vectors.py` implementa exatamente a mesma aritmética.

#![allow(
    clippy::arithmetic_side_effects,
    clippy::as_conversions,
    clippy::cast_possible_truncation,
    clippy::doc_markdown,
    clippy::indexing_slicing,
    clippy::manual_unwrap_or,
    clippy::option_if_let_else,
    clippy::unnecessary_fallible_conversions,
    reason = "aritmética de ponto fixo e LUT derivada da spec: limites são explícitos"
)]

/// Denominador do ponto fixo Q30.
pub const Q: i128 = 1_i128 << 30;
/// π em Q30.
pub const PI_Q: i128 = 3_373_259_426;
/// π/2 em Q30.
pub const PI_HALF_Q: i128 = 1_686_629_713;

const THRESHOLD_Q: i128 = 3_361_671;
const LINEAR_GAIN_Q: i128 = 13_872_744_366;
const GAMMA_GAIN_Q: i128 = 1_132_797_624;
const GAMMA_OFFSET_Q: i128 = 59_055_800;

const LMS_L_A_Q: i128 = 425_564_448;
const LMS_L_B_Q: i128 = 231_717_520;
const LMS_M_A_Q: i128 = -113_345_632;
const LMS_M_B_Q: i128 = -68_562_896;
const LMS_S_A_Q: i128 = -96_082_904;
const LMS_S_B_Q: i128 = -1_386_722_048;

const RGB_R_L_Q: i128 = 4_377_368_028;
const RGB_R_M_Q: i128 = -3_551_628_277;
const RGB_R_S_Q: i128 = 248_002_073;
const RGB_G_L_Q: i128 = -1_361_974_937;
const RGB_G_M_Q: i128 = 2_802_205_672;
const RGB_G_S_Q: i128 = -366_488_911;
const RGB_B_L_Q: i128 = -4_505_513;
const RGB_B_M_Q: i128 = -755_289_986;
const RGB_B_S_Q: i128 = 1_833_537_324;

#[rustfmt::skip]
const LINEAR: [u32; 256] = [
    0, 304, 607, 911, 1_214, 1_518, 1_821, 2_125, 2_428, 2_732, 3_035, 3_347, 3_677, 4_025,
    4_391, 4_777, 5_182, 5_605, 6_049, 6_512, 6_995, 7_499, 8_023, 8_568, 9_134, 9_721, 10_330,
    10_960, 11_612, 12_286, 12_983, 13_702, 14_444, 15_209, 15_996, 16_807, 17_642, 18_500,
    19_382, 20_289, 21_219, 22_174, 23_153, 24_158, 25_187, 26_241, 27_321, 28_426, 29_557,
    30_713, 31_896, 33_105, 34_340, 35_601, 36_889, 38_204, 39_546, 40_915, 42_311, 43_735,
    45_186, 46_665, 48_172, 49_707, 51_269, 52_861, 54_480, 56_128, 57_805, 59_511, 61_246,
    63_010, 64_803, 66_626, 68_478, 70_360, 72_272, 74_214, 76_185, 78_187, 80_220, 82_283,
    84_376, 86_500, 88_656, 90_842, 93_059, 95_307, 97_587, 99_899, 102_242, 104_616, 107_023,
    109_462, 111_932, 114_435, 116_971, 119_538, 122_139, 124_772, 127_438, 130_136, 132_868,
    135_633, 138_432, 141_263, 144_128, 147_027, 149_960, 152_926, 155_926, 158_961, 162_029,
    165_132, 168_269, 171_441, 174_647, 177_888, 181_164, 184_475, 187_821, 191_202, 194_618,
    198_069, 201_556, 205_079, 208_637, 212_231, 215_861, 219_526, 223_228, 226_966, 230_740,
    234_551, 238_398, 242_281, 246_201, 250_158, 254_152, 258_183, 262_251, 266_356, 270_498,
    274_677, 278_894, 283_149, 287_441, 291_771, 296_138, 300_544, 304_987, 309_469, 313_989,
    318_547, 323_143, 327_778, 332_452, 337_164, 341_914, 346_704, 351_533, 356_400, 361_307,
    366_253, 371_238, 376_262, 381_326, 386_429, 391_572, 396_755, 401_978, 407_240, 412_543,
    417_885, 423_268, 428_690, 434_154, 439_657, 445_201, 450_786, 456_411, 462_077, 467_784,
    473_531, 479_320, 485_150, 491_021, 496_933, 502_886, 508_881, 514_918, 520_996, 527_115,
    533_276, 539_479, 545_724, 552_011, 558_340, 564_712, 571_125, 577_580, 584_078, 590_619,
    597_202, 603_827, 610_496, 617_207, 623_960, 630_757, 637_597, 644_480, 651_406, 658_375,
    665_387, 672_443, 679_542, 686_685, 693_872, 701_102, 708_376, 715_694, 723_055, 730_461,
    737_910, 745_404, 752_942, 760_525, 768_151, 775_822, 783_538, 791_298, 799_103, 806_952,
    814_847, 822_786, 830_770, 838_799, 846_873, 854_993, 863_157, 871_367, 879_622, 887_923,
    896_269, 904_661, 913_099, 921_582, 930_111, 938_686, 947_307, 955_973, 964_686, 973_445,
    982_251, 991_102, 1_000_000,
];

/// Multiplicação em Q30, com divisão euclidiana idêntica à do gerador Python.
fn mul_q(left: i128, right: i128) -> i128 {
    left.saturating_mul(right).div_euclid(Q)
}

/// Potência inteira em Q30; `times` é pequeno (5 ou 12).
fn pow_q(base: i128, times: usize) -> i128 {
    let mut value = Q;
    let mut index = 0_usize;
    while index < times {
        value = mul_q(value, base);
        index = index.saturating_add(1);
    }
    value
}

/// Raiz 12ª em Q30 por busca binária sobre a multiplicação Q30 repetida.
fn root12_q(value: i128) -> i128 {
    let mut low = 0_i128;
    let mut high = Q.saturating_add(1);
    while high.saturating_sub(low) > 1 {
        let mid = low.saturating_add(high.saturating_sub(low) / 2);
        if pow_q(mid, 12) <= value {
            low = mid;
        } else {
            high = mid;
        }
    }
    low
}

/// Seno em Q30 para `x` em `[0, π/2]`; oito termos ímpares de Taylor.
fn sin_q(x: i128) -> i128 {
    let x2 = mul_q(x, x);
    let mut term = x;
    let mut sum = x;
    let mut n = 1_usize;
    while n <= 7 {
        let divisor = (n.saturating_mul(2)).saturating_mul(n.saturating_mul(2).saturating_add(1));
        term = mul_q(term, x2).div_euclid(i128::try_from(divisor).unwrap_or(1));
        sum = if n % 2 == 1 {
            sum.saturating_sub(term)
        } else {
            sum.saturating_add(term)
        };
        n = n.saturating_add(1);
    }
    sum
}

/// Cosseno em Q30 para `x` em `[0, π/2]`; oito termos pares de Taylor.
fn cos_q(x: i128) -> i128 {
    let x2 = mul_q(x, x);
    let mut term = Q;
    let mut sum = Q;
    let mut n = 1_usize;
    while n <= 7 {
        let divisor = (n.saturating_mul(2).saturating_sub(1)).saturating_mul(n.saturating_mul(2));
        term = mul_q(term, x2).div_euclid(i128::try_from(divisor).unwrap_or(1));
        sum = if n % 2 == 1 {
            sum.saturating_sub(term)
        } else {
            sum.saturating_add(term)
        };
        n = n.saturating_add(1);
    }
    sum
}

fn channels_to_luminance(channels: (u8, u8, u8)) -> u32 {
    let red = u64::from(LINEAR[usize::from(channels.0)]);
    let green = u64::from(LINEAR[usize::from(channels.1)]);
    let blue = u64::from(LINEAR[usize::from(channels.2)]);
    red.saturating_mul(2126)
        .saturating_add(green.saturating_mul(7152))
        .saturating_add(blue.saturating_mul(722))
        .saturating_div(10_000) as u32
}

/// Contraste WCAG em pontos base. Usa a mesma LUT derivada da spec que o crate público.
#[must_use]
pub fn contrast_bp(first: (u8, u8, u8), second: (u8, u8, u8)) -> u32 {
    let high = channels_to_luminance(first).max(channels_to_luminance(second));
    let low = channels_to_luminance(first).min(channels_to_luminance(second));
    high.saturating_add(50_000)
        .saturating_mul(100)
        .saturating_div(low.saturating_add(50_000))
}

/// Converte milionésimos de grau para o par (seno, cosseno) em Q30.
fn sin_cos_degrees(degrees: i64) -> (i128, i128) {
    let full = 360_000_000_i64;
    let normalized = i128::try_from(degrees.rem_euclid(full)).unwrap_or(0);
    let quarter = 90_000_000_i128;
    let quadrant = normalized / quarter;
    let local = normalized % quarter;
    let radians = local.saturating_mul(PI_HALF_Q).div_euclid(quarter);
    let sine = sin_q(radians);
    let cosine = cos_q(radians);
    match quadrant {
        0 => (sine, cosine),
        1 => (cosine, sine.saturating_mul(-1)),
        2 => (sine.saturating_mul(-1), cosine.saturating_mul(-1)),
        _ => (cosine.saturating_mul(-1), sine),
    }
}

/// Codifica um canal linear Q30 em sRGB Q30 com raiz 12ª inteira.
fn encode_channel(linear: i128) -> i128 {
    let value = linear.clamp(0, Q);
    if value <= THRESHOLD_Q {
        mul_q(LINEAR_GAIN_Q, value)
    } else {
        let root = root12_q(value);
        mul_q(GAMMA_GAIN_Q, pow_q(root, 5)).saturating_sub(GAMMA_OFFSET_Q)
    }
}

fn channel_byte(encoded: i128) -> u8 {
    let scaled = encoded
        .clamp(0, Q)
        .saturating_mul(255)
        .saturating_add(Q / 2)
        .div_euclid(Q);
    match u8::try_from(scaled) {
        Ok(value) => value,
        Err(_) => 255,
    }
}

/// Converte OKLCH (milionésimos) para os três canais sRGB, com arredondamento half-up.
#[must_use]
pub fn oklch_to_srgb(l: i64, c: i64, h: i64) -> (u8, u8, u8) {
    let lightness = i128::try_from(l)
        .unwrap_or(0)
        .saturating_mul(Q)
        .div_euclid(1_000_000);
    let chroma = i128::try_from(c)
        .unwrap_or(0)
        .saturating_mul(Q)
        .div_euclid(1_000_000);
    let (sine, cosine) = sin_cos_degrees(h);
    let a = mul_q(chroma, cosine);
    let b = mul_q(chroma, sine);

    let l_ms = lightness
        .saturating_add(mul_q(LMS_L_A_Q, a))
        .saturating_add(mul_q(LMS_L_B_Q, b));
    let m_ms = lightness
        .saturating_add(mul_q(LMS_M_A_Q, a))
        .saturating_add(mul_q(LMS_M_B_Q, b));
    let s_ms = lightness
        .saturating_add(mul_q(LMS_S_A_Q, a))
        .saturating_add(mul_q(LMS_S_B_Q, b));

    let l_linear = mul_q(mul_q(l_ms, l_ms), l_ms).clamp(0, Q);
    let m_linear = mul_q(mul_q(m_ms, m_ms), m_ms).clamp(0, Q);
    let s_linear = mul_q(mul_q(s_ms, s_ms), s_ms).clamp(0, Q);

    let red = encode_channel(
        mul_q(RGB_R_L_Q, l_linear)
            .saturating_add(mul_q(RGB_R_M_Q, m_linear))
            .saturating_add(mul_q(RGB_R_S_Q, s_linear)),
    );
    let green = encode_channel(
        mul_q(RGB_G_L_Q, l_linear)
            .saturating_add(mul_q(RGB_G_M_Q, m_linear))
            .saturating_add(mul_q(RGB_G_S_Q, s_linear)),
    );
    let blue = encode_channel(
        mul_q(RGB_B_L_Q, l_linear)
            .saturating_add(mul_q(RGB_B_M_Q, m_linear))
            .saturating_add(mul_q(RGB_B_S_Q, s_linear)),
    );

    (channel_byte(red), channel_byte(green), channel_byte(blue))
}

/// Interpreta um número decimal como milionésimos, sem ponto flutuante.
#[must_use]
pub fn parse_millionths(raw: &str) -> Option<i64> {
    let (sign, body) = match raw.as_bytes().first() {
        Some(b'-') => (-1_i64, &raw[1..]),
        Some(b'+') => (1_i64, &raw[1..]),
        _ => (1_i64, raw),
    };
    let (whole, fraction) = match body.split_once('.') {
        Some((whole, fraction)) => (whole, Some(fraction)),
        None => (body, None),
    };
    if whole.is_empty() || !whole.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    let mut value = 0_i64;
    for byte in whole.bytes() {
        value = value
            .saturating_mul(10)
            .saturating_add(i64::from(byte - b'0'));
    }
    value = value.saturating_mul(1_000_000);
    if let Some(fraction) = fraction {
        if !fraction.bytes().all(|byte| byte.is_ascii_digit()) {
            return None;
        }
        let mut digits = 0_usize;
        for byte in fraction.bytes().take(6) {
            value = value.saturating_add(i64::from(byte - b'0').saturating_mul(
                10_i64.saturating_pow(u32::try_from(5_usize.saturating_sub(digits)).unwrap_or(0)),
            ));
            digits = digits.saturating_add(1);
        }
    }
    Some(value.saturating_mul(sign))
}

/// Valida e converte os três componentes textuais de `oklch(...)`.
#[must_use]
pub fn parse_oklch(l: &str, c: &str, h: &str) -> Option<(i64, i64, i64)> {
    let lightness = parse_millionths(l)?;
    let chroma = parse_millionths(c)?;
    let hue = parse_millionths(h)?;
    if !(0..=1_000_000).contains(&lightness)
        || !(0..=400_000).contains(&chroma)
        || !(0..=360_000_000).contains(&hue)
    {
        return None;
    }
    Some((lightness, chroma, hue))
}

#[cfg(test)]
mod tests {
    use super::{contrast_bp, oklch_to_srgb, parse_millionths, parse_oklch};

    #[test]
    fn millionths_are_exact() {
        assert_eq!(parse_millionths("0.24"), Some(240_000));
        assert_eq!(parse_millionths("1"), Some(1_000_000));
        assert_eq!(parse_millionths("0.1234567"), Some(123_456));
        assert_eq!(parse_millionths("x"), None);
        assert_eq!(
            parse_oklch("0.24", "0.02", "250"),
            Some((240_000, 20_000, 250_000_000))
        );
    }

    #[test]
    fn endpoints_are_in_gamut() {
        assert_eq!(oklch_to_srgb(0, 0, 0), (0, 0, 0));
        assert_eq!(oklch_to_srgb(1_000_000, 0, 0), (255, 255, 255));
        let (r, g, b) = oklch_to_srgb(240_000, 20_000, 250_000_000);
        assert!(r < g && b > g, "azul OKLCH: {r}, {g}, {b}");
        assert!(contrast_bp((0, 0, 0), (255, 255, 255)) >= 2_100);
    }
}
