#!/usr/bin/env python3
"""Gera vetores de referência inteiros para OKLCH -> sRGB.

A aritmética é a mesma de `crates/css-auy-macros-core/src/color.rs`: Q30,
Taylor com oito termos, matrizes inteiras e raiz 12ª inteira. Nenhum float
participa da conversão. `--check` falha se os arquivos versionados divergirem.
"""

from __future__ import annotations

import argparse
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
JSON_PATH = ROOT / "oklch_vectors.json"
RUST_PATH = ROOT / "crates/css-auy-macros-core/tests/oklch.rs"

Q = 1 << 30
PI_HALF_Q = 1_686_629_713
THRESHOLD_Q = 3_361_671
LINEAR_GAIN_Q = 13_872_744_366
GAMMA_GAIN_Q = 1_132_797_624
GAMMA_OFFSET_Q = 59_055_800

LMS_L_A_Q = 425_564_448
LMS_L_B_Q = 231_717_520
LMS_M_A_Q = -113_345_632
LMS_M_B_Q = -68_562_896
LMS_S_A_Q = -96_082_904
LMS_S_B_Q = -1_386_722_048

RGB_R_L_Q = 4_377_368_028
RGB_R_M_Q = -3_551_628_277
RGB_R_S_Q = 248_002_073
RGB_G_L_Q = -1_361_974_937
RGB_G_M_Q = 2_802_205_672
RGB_G_S_Q = -366_488_911
RGB_B_L_Q = -4_505_513
RGB_B_M_Q = -755_289_986
RGB_B_S_Q = 1_833_537_324

I128_MIN = -(1 << 127)
I128_MAX = (1 << 127) - 1


def sat(value: int) -> int:
    """Saturação i128, espelhando `saturating_*` do Rust."""
    return min(I128_MAX, max(I128_MIN, value))


def mul_q(left: int, right: int) -> int:
    return sat(left * right) // Q


def pow_q(base: int, times: int) -> int:
    value = Q
    for _ in range(times):
        value = mul_q(value, base)
    return value


def root12_q(value: int) -> int:
    low, high = 0, Q + 1
    while high - low > 1:
        mid = low + (high - low) // 2
        if pow_q(mid, 12) <= value:
            low = mid
        else:
            high = mid
    return low


def sin_q(x: int) -> int:
    x2 = mul_q(x, x)
    term = x
    total = x
    for n in range(1, 8):
        divisor = (2 * n) * (2 * n + 1)
        term = mul_q(term, x2) // divisor
        total = sat(total - term) if n % 2 == 1 else sat(total + term)
    return total


def cos_q(x: int) -> int:
    x2 = mul_q(x, x)
    term = Q
    total = Q
    for n in range(1, 8):
        divisor = (2 * n - 1) * (2 * n)
        term = mul_q(term, x2) // divisor
        total = sat(total - term) if n % 2 == 1 else sat(total + term)
    return total


def sin_cos_degrees(degrees: int) -> tuple[int, int]:
    normalized = degrees % 360_000_000
    quadrant = normalized // 90_000_000
    local = normalized % 90_000_000
    radians = (local * PI_HALF_Q) // 90_000_000
    sine, cosine = sin_q(radians), cos_q(radians)
    return [
        (sine, cosine),
        (cosine, -sine),
        (-sine, -cosine),
        (-cosine, sine),
    ][quadrant]


def encode_channel(linear: int) -> int:
    value = min(Q, max(0, linear))
    if value <= THRESHOLD_Q:
        return mul_q(LINEAR_GAIN_Q, value)
    root = root12_q(value)
    return sat(mul_q(GAMMA_GAIN_Q, pow_q(root, 5)) - GAMMA_OFFSET_Q)


def channel_byte(encoded: int) -> int:
    scaled = (min(Q, max(0, encoded)) * 255 + Q // 2) // Q
    return min(255, max(0, scaled))


def oklch_to_srgb(l: int, c: int, h: int) -> tuple[int, int, int]:
    lightness = (l * Q) // 1_000_000
    chroma = (c * Q) // 1_000_000
    sine, cosine = sin_cos_degrees(h)
    a = mul_q(chroma, cosine)
    b = mul_q(chroma, sine)

    l_ms = sat(lightness + mul_q(LMS_L_A_Q, a) + mul_q(LMS_L_B_Q, b))
    m_ms = sat(lightness + mul_q(LMS_M_A_Q, a) + mul_q(LMS_M_B_Q, b))
    s_ms = sat(lightness + mul_q(LMS_S_A_Q, a) + mul_q(LMS_S_B_Q, b))

    l_linear = min(Q, max(0, mul_q(mul_q(l_ms, l_ms), l_ms)))
    m_linear = min(Q, max(0, mul_q(mul_q(m_ms, m_ms), m_ms)))
    s_linear = min(Q, max(0, mul_q(mul_q(s_ms, s_ms), s_ms)))

    red = encode_channel(
        sat(mul_q(RGB_R_L_Q, l_linear) + mul_q(RGB_R_M_Q, m_linear) + mul_q(RGB_R_S_Q, s_linear))
    )
    green = encode_channel(
        sat(mul_q(RGB_G_L_Q, l_linear) + mul_q(RGB_G_M_Q, m_linear) + mul_q(RGB_G_S_Q, s_linear))
    )
    blue = encode_channel(
        sat(mul_q(RGB_B_L_Q, l_linear) + mul_q(RGB_B_M_Q, m_linear) + mul_q(RGB_B_S_Q, s_linear))
    )
    return channel_byte(red), channel_byte(green), channel_byte(blue)


def rounded(value: int, divisor: int) -> int:
    """Arredondamento half-up sem ponto flutuante."""
    return (2 * value + divisor) // (2 * divisor)


def samples() -> list[tuple[int, int, int]]:
    return [
        (rounded(i * 1_000_000, 15), rounded(j * 400_000, 15), k * 24_000_000)
        for i in range(16)
        for j in range(16)
        for k in range(16)
    ]


def render_json(vectors: list[tuple[int, int, int, int, int, int]]) -> str:
    payload = {
        "algorithm": "oklch-q30-v1",
        "samples": len(vectors),
        "vectors": [
            {"l": l, "c": c, "h": h, "rgb": [r, g, b]}
            for l, c, h, r, g, b in vectors
        ],
    }
    return json.dumps(payload, ensure_ascii=True, indent=2) + "\n"



def rust_int(value: int) -> str:
    digits = str(value)
    sign = "-" if digits.startswith("-") else ""
    body = digits.lstrip("-")
    groups = []
    while body:
        groups.append(body[-3:])
        body = body[:-3]
    return sign + "_".join(reversed(groups))
def render_rust(vectors: list[tuple[int, int, int, int, int, int]]) -> str:
    lines = [
        "//! Gerado por `tools/gen_oklch_vectors.py`. Não editar.",
        "//! 4096 amostras exatas: Python e Rust devem produzir os mesmos `u8`.",
        "#![allow(clippy::type_complexity, reason = \"vetor de referência gerado\")]",
        "",
        "use css_auy_macros_core::oklch_to_srgb;",
        "",
        "const VECTORS: &[(i64, i64, i64, u8, u8, u8)] = &[",
    ]
    lines.extend(
        f"    ({rust_int(l)}, {rust_int(c)}, {rust_int(h)}, {r}, {g}, {b}),"
        for l, c, h, r, g, b in vectors
    )
    lines.extend(
        [
            "];",
            "",
            "#[test]",
            "fn python_rust_parity_is_exact() {",
            "    for &(l, c, h, r, g, b) in VECTORS {",
            "        assert_eq!(oklch_to_srgb(l, c, h), (r, g, b), \"amostra {l}/{c}/{h}\");",
            "    }",
            "    assert_eq!(VECTORS.len(), 4096);",
            "}",
            "",
        ]
    )
    return "\n".join(lines)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--check", action="store_true", help="falha se os arquivos estiverem desatualizados"
    )
    args = parser.parse_args()

    vectors = [
        (*components, *oklch_to_srgb(*components)) for components in samples()
    ]
    if len(vectors) != 4096:
        print("esperados 4096 vetores")
        return 1

    outputs = {JSON_PATH: render_json(vectors), RUST_PATH: render_rust(vectors)}
    if args.check:
        for path, expected in outputs.items():
            actual = path.read_text(encoding="utf-8") if path.exists() else ""
            if actual != expected:
                print(f"desatualizado: {path.relative_to(ROOT)}")
                return 1
        print("ok: 4096 vetores, Python e arquivos versionados coerentes")
        return 0

    for path, content in outputs.items():
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(content, encoding="utf-8")
        print(f"gerado: {path.relative_to(ROOT)}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
