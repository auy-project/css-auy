//! Gerado por `tools/gen_tw_spec.py`. Não editar.
#![allow(
    missing_docs,
    reason = "tabela derivada da spec; a documentação vive em spec/tailwind.toml"
)]
#![allow(
    dead_code,
    clippy::redundant_pub_crate,
    reason = "cópia das tabelas públicas em módulo privado"
)]

#[rustfmt::skip]
pub(crate) const UTILITIES: &[&str] = &[
    "bg-black", "bg-white", "bg-zinc-100", "bg-zinc-200", "bg-zinc-300", "bg-zinc-50",
    "bg-zinc-700", "bg-zinc-800", "bg-zinc-900", "block", "border", "border-0", "border-2",
    "border-zinc-200", "border-zinc-300", "border-zinc-700", "border-zinc-800", "flex",
    "font-bold", "font-medium", "font-normal", "font-semibold", "gap-0", "gap-1", "gap-2",
    "gap-3", "gap-4", "gap-6", "gap-8", "grid", "h-full", "h-screen", "hidden", "inline",
    "inline-flex", "items-center", "items-start", "justify-between", "justify-center",
    "leading-loose", "leading-none", "leading-normal", "leading-relaxed", "leading-tight",
    "list-disc", "list-none", "m-0", "m-1", "m-2", "m-4", "m-6", "max-w-lg", "max-w-md",
    "max-w-sm", "min-h-screen", "mt-0", "mt-1", "mt-2", "mt-4", "opacity-0", "opacity-100",
    "opacity-25", "opacity-50", "opacity-75", "outline-0", "outline-1", "outline-2",
    "outline-4", "outline-none", "outline-offset-0", "outline-offset-1", "outline-offset-2",
    "outline-offset-4", "p-0", "p-1", "p-2", "p-3", "p-4", "p-6", "p-8", "px-0", "px-1",
    "px-2", "px-3", "px-4", "px-6", "px-8", "py-0", "py-0.5", "py-1", "py-1.5", "py-2",
    "py-2.5", "py-3", "py-4", "py-6", "rounded-full", "rounded-lg", "rounded-md", "rounded-sm",
    "shadow-md", "shadow-sm", "text-2xl", "text-base", "text-black", "text-center",
    "text-left", "text-lg", "text-sm", "text-white", "text-xl", "text-xs", "text-zinc-100",
    "text-zinc-200", "text-zinc-300", "text-zinc-50", "text-zinc-700", "text-zinc-800",
    "text-zinc-900", "tracking-tight", "transition", "transition-all", "transition-colors",
    "transition-none", "transition-opacity", "user-select-auto", "user-select-none", "w-auto",
    "w-full",
];

#[rustfmt::skip]
pub(crate) const VARIANTS: &[&str] = &[
    "active", "checked", "disabled", "focus-visible", "hover", "lg", "md", "motion-reduce",
    "motion-safe", "print", "xl",
];

const MAX_DISTANCE: usize = 64;

const fn same_text(left: &str, right: &str) -> bool {
    let mut left_bytes = left.as_bytes();
    let mut right_bytes = right.as_bytes();
    loop {
        match (left_bytes.split_first(), right_bytes.split_first()) {
            (None, None) => return true,
            (Some((left_head, left_tail)), Some((right_head, right_tail)))
                if *left_head == *right_head =>
            {
                left_bytes = left_tail;
                right_bytes = right_tail;
            }
            _ => return false,
        }
    }
}

pub(crate) const fn is_allowed(candidate: &str) -> bool {
    let mut rest = UTILITIES;
    while let Some((head, tail)) = rest.split_first() {
        if same_text(head, candidate) {
            return true;
        }
        rest = tail;
    }
    false
}

pub(crate) const fn is_variant(candidate: &str) -> bool {
    let mut rest = VARIANTS;
    while let Some((head, tail)) = rest.split_first() {
        if same_text(head, candidate) {
            return true;
        }
        rest = tail;
    }
    false
}

/// Distância de edição limitada, sem alocação: empates são resolvidos pela ordem
/// léxica em `nearest`, não por ordem de iteração.
fn bounded_distance(left: &str, right: &str) -> usize {
    if left.len() >= MAX_DISTANCE || right.len() >= MAX_DISTANCE {
        return MAX_DISTANCE;
    }
    let mut previous = [0usize; MAX_DISTANCE];
    let mut current = [0usize; MAX_DISTANCE];
    let right_len = right.len();
    let mut column = 0;
    while column <= right_len {
        if let Some(slot) = previous.get_mut(column) {
            *slot = column;
        }
        column = column.saturating_add(1);
    }
    let mut row = 1;
    while row <= left.len() {
        if let Some(slot) = current.get_mut(0) {
            *slot = row;
        }
        column = 1;
        while column <= right_len {
            let left_byte = left.as_bytes().get(row.saturating_sub(1));
            let right_byte = right.as_bytes().get(column.saturating_sub(1));
            let substitute = previous
                .get(column.saturating_sub(1))
                .copied()
                .unwrap_or(MAX_DISTANCE)
                .saturating_add(usize::from(left_byte != right_byte));
            let delete = previous
                .get(column)
                .copied()
                .unwrap_or(MAX_DISTANCE)
                .saturating_add(1);
            let insert = current
                .get(column.saturating_sub(1))
                .copied()
                .unwrap_or(MAX_DISTANCE)
                .saturating_add(1);
            let value = substitute.min(delete).min(insert);
            if let Some(slot) = current.get_mut(column) {
                *slot = value;
            }
            column = column.saturating_add(1);
        }
        core::mem::swap(&mut previous, &mut current);
        row = row.saturating_add(1);
    }
    previous.get(right_len).copied().unwrap_or(MAX_DISTANCE)
}

/// Sugestão determinística: menor distância de edição, desempate lexicográfico.
pub(crate) fn nearest(candidate: &str, choices: &[&'static str]) -> Option<&'static str> {
    let mut best: Option<(&'static str, usize)> = None;
    for &choice in choices {
        let distance = bounded_distance(candidate, choice);
        let improve = match best {
            None => true,
            Some((current, current_distance)) => {
                distance < current_distance || (distance == current_distance && choice < current)
            }
        };
        if improve {
            best = Some((choice, distance));
        }
    }
    best.map(|(choice, _)| choice)
}

pub(crate) fn nearest_utility(candidate: &str) -> Option<&'static str> {
    nearest(candidate, UTILITIES)
}

pub(crate) fn nearest_variant(candidate: &str) -> Option<&'static str> {
    nearest(candidate, VARIANTS)
}

pub(crate) const SPEC_SHA256: &str =
    "7ae14826b815f42339d485cc415045aa9ca58172629c0e2119d2e506436e9f8b";
pub(crate) const NO_IMPORTANT: bool = true;
pub(crate) const NO_ARBITRARY: bool = true;
pub(crate) const NO_TRANSITION_ALL: bool = true;
pub(crate) const OUTLINE_NONE_REQUIRES_FOCUS_VISIBLE: bool = true;
pub(crate) const NO_LIST_NONE: bool = true;
pub(crate) const NO_USER_SELECT_NONE: bool = true;
pub(crate) const PREFER_FOCUS_VISIBLE: bool = true;
pub(crate) const TRANSITION_ALL: &str = "transition-all";
pub(crate) const LIST_NONE: &str = "list-none";
pub(crate) const USER_SELECT_NONE: &str = "user-select-none";
pub(crate) const OUTLINE_NONE: &str = "outline-none";
pub(crate) const OUTLINE_PREFIX: &str = "outline";
pub(crate) const FOCUS_VARIANT: &str = "focus";
pub(crate) const FOCUS_VISIBLE_VARIANT: &str = "focus-visible";
pub(crate) const BASE_FOR_VARIANTS: &str = "flex";
