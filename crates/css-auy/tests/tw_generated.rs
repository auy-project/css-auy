//! Gerado por `tools/gen_tw_spec.py`. Não editar.
#![allow(
    missing_docs,
    reason = "tabela derivada da spec; a documentação vive em spec/tailwind.toml"
)]
#![cfg(feature = "tailwind")]
#![allow(clippy::too_many_lines, reason = "uma asserção por utility da spec")]

use css_auy::tw::tw;

#[test]
fn accepts_every_generated_utility() {
    assert_eq!(tw!("bg-black").as_str(), "bg-black");
    assert_eq!(tw!("bg-white").as_str(), "bg-white");
    assert_eq!(tw!("bg-zinc-100").as_str(), "bg-zinc-100");
    assert_eq!(tw!("bg-zinc-200").as_str(), "bg-zinc-200");
    assert_eq!(tw!("bg-zinc-300").as_str(), "bg-zinc-300");
    assert_eq!(tw!("bg-zinc-50").as_str(), "bg-zinc-50");
    assert_eq!(tw!("bg-zinc-700").as_str(), "bg-zinc-700");
    assert_eq!(tw!("bg-zinc-800").as_str(), "bg-zinc-800");
    assert_eq!(tw!("bg-zinc-900").as_str(), "bg-zinc-900");
    assert_eq!(tw!("block").as_str(), "block");
    assert_eq!(tw!("border").as_str(), "border");
    assert_eq!(tw!("border-0").as_str(), "border-0");
    assert_eq!(tw!("border-2").as_str(), "border-2");
    assert_eq!(tw!("border-zinc-200").as_str(), "border-zinc-200");
    assert_eq!(tw!("border-zinc-300").as_str(), "border-zinc-300");
    assert_eq!(tw!("border-zinc-700").as_str(), "border-zinc-700");
    assert_eq!(tw!("border-zinc-800").as_str(), "border-zinc-800");
    assert_eq!(tw!("flex").as_str(), "flex");
    assert_eq!(tw!("font-bold").as_str(), "font-bold");
    assert_eq!(tw!("font-medium").as_str(), "font-medium");
    assert_eq!(tw!("font-normal").as_str(), "font-normal");
    assert_eq!(tw!("font-semibold").as_str(), "font-semibold");
    assert_eq!(tw!("gap-0").as_str(), "gap-0");
    assert_eq!(tw!("gap-1").as_str(), "gap-1");
    assert_eq!(tw!("gap-2").as_str(), "gap-2");
    assert_eq!(tw!("gap-3").as_str(), "gap-3");
    assert_eq!(tw!("gap-4").as_str(), "gap-4");
    assert_eq!(tw!("gap-6").as_str(), "gap-6");
    assert_eq!(tw!("gap-8").as_str(), "gap-8");
    assert_eq!(tw!("grid").as_str(), "grid");
    assert_eq!(tw!("h-full").as_str(), "h-full");
    assert_eq!(tw!("h-screen").as_str(), "h-screen");
    assert_eq!(tw!("hidden").as_str(), "hidden");
    assert_eq!(tw!("inline").as_str(), "inline");
    assert_eq!(tw!("inline-flex").as_str(), "inline-flex");
    assert_eq!(tw!("items-center").as_str(), "items-center");
    assert_eq!(tw!("items-start").as_str(), "items-start");
    assert_eq!(tw!("justify-between").as_str(), "justify-between");
    assert_eq!(tw!("justify-center").as_str(), "justify-center");
    assert_eq!(tw!("leading-loose").as_str(), "leading-loose");
    assert_eq!(tw!("leading-none").as_str(), "leading-none");
    assert_eq!(tw!("leading-normal").as_str(), "leading-normal");
    assert_eq!(tw!("leading-relaxed").as_str(), "leading-relaxed");
    assert_eq!(tw!("leading-tight").as_str(), "leading-tight");
    assert_eq!(tw!("list-disc").as_str(), "list-disc");
    assert_eq!(tw!("m-0").as_str(), "m-0");
    assert_eq!(tw!("m-1").as_str(), "m-1");
    assert_eq!(tw!("m-2").as_str(), "m-2");
    assert_eq!(tw!("m-4").as_str(), "m-4");
    assert_eq!(tw!("m-6").as_str(), "m-6");
    assert_eq!(tw!("max-w-lg").as_str(), "max-w-lg");
    assert_eq!(tw!("max-w-md").as_str(), "max-w-md");
    assert_eq!(tw!("max-w-sm").as_str(), "max-w-sm");
    assert_eq!(tw!("min-h-screen").as_str(), "min-h-screen");
    assert_eq!(tw!("mt-0").as_str(), "mt-0");
    assert_eq!(tw!("mt-1").as_str(), "mt-1");
    assert_eq!(tw!("mt-2").as_str(), "mt-2");
    assert_eq!(tw!("mt-4").as_str(), "mt-4");
    assert_eq!(tw!("opacity-0").as_str(), "opacity-0");
    assert_eq!(tw!("opacity-100").as_str(), "opacity-100");
    assert_eq!(tw!("opacity-25").as_str(), "opacity-25");
    assert_eq!(tw!("opacity-50").as_str(), "opacity-50");
    assert_eq!(tw!("opacity-75").as_str(), "opacity-75");
    assert_eq!(tw!("outline-0").as_str(), "outline-0");
    assert_eq!(tw!("outline-1").as_str(), "outline-1");
    assert_eq!(tw!("outline-2").as_str(), "outline-2");
    assert_eq!(tw!("outline-4").as_str(), "outline-4");
    assert_eq!(tw!("outline-offset-0").as_str(), "outline-offset-0");
    assert_eq!(tw!("outline-offset-1").as_str(), "outline-offset-1");
    assert_eq!(tw!("outline-offset-2").as_str(), "outline-offset-2");
    assert_eq!(tw!("outline-offset-4").as_str(), "outline-offset-4");
    assert_eq!(tw!("p-0").as_str(), "p-0");
    assert_eq!(tw!("p-1").as_str(), "p-1");
    assert_eq!(tw!("p-2").as_str(), "p-2");
    assert_eq!(tw!("p-3").as_str(), "p-3");
    assert_eq!(tw!("p-4").as_str(), "p-4");
    assert_eq!(tw!("p-6").as_str(), "p-6");
    assert_eq!(tw!("p-8").as_str(), "p-8");
    assert_eq!(tw!("px-0").as_str(), "px-0");
    assert_eq!(tw!("px-1").as_str(), "px-1");
    assert_eq!(tw!("px-2").as_str(), "px-2");
    assert_eq!(tw!("px-3").as_str(), "px-3");
    assert_eq!(tw!("px-4").as_str(), "px-4");
    assert_eq!(tw!("px-6").as_str(), "px-6");
    assert_eq!(tw!("px-8").as_str(), "px-8");
    assert_eq!(tw!("py-0").as_str(), "py-0");
    assert_eq!(tw!("py-0.5").as_str(), "py-0.5");
    assert_eq!(tw!("py-1").as_str(), "py-1");
    assert_eq!(tw!("py-1.5").as_str(), "py-1.5");
    assert_eq!(tw!("py-2").as_str(), "py-2");
    assert_eq!(tw!("py-2.5").as_str(), "py-2.5");
    assert_eq!(tw!("py-3").as_str(), "py-3");
    assert_eq!(tw!("py-4").as_str(), "py-4");
    assert_eq!(tw!("py-6").as_str(), "py-6");
    assert_eq!(tw!("rounded-full").as_str(), "rounded-full");
    assert_eq!(tw!("rounded-lg").as_str(), "rounded-lg");
    assert_eq!(tw!("rounded-md").as_str(), "rounded-md");
    assert_eq!(tw!("rounded-sm").as_str(), "rounded-sm");
    assert_eq!(tw!("shadow-md").as_str(), "shadow-md");
    assert_eq!(tw!("shadow-sm").as_str(), "shadow-sm");
    assert_eq!(tw!("text-2xl").as_str(), "text-2xl");
    assert_eq!(tw!("text-base").as_str(), "text-base");
    assert_eq!(tw!("text-black").as_str(), "text-black");
    assert_eq!(tw!("text-center").as_str(), "text-center");
    assert_eq!(tw!("text-left").as_str(), "text-left");
    assert_eq!(tw!("text-lg").as_str(), "text-lg");
    assert_eq!(tw!("text-sm").as_str(), "text-sm");
    assert_eq!(tw!("text-white").as_str(), "text-white");
    assert_eq!(tw!("text-xl").as_str(), "text-xl");
    assert_eq!(tw!("text-xs").as_str(), "text-xs");
    assert_eq!(tw!("text-zinc-100").as_str(), "text-zinc-100");
    assert_eq!(tw!("text-zinc-200").as_str(), "text-zinc-200");
    assert_eq!(tw!("text-zinc-300").as_str(), "text-zinc-300");
    assert_eq!(tw!("text-zinc-50").as_str(), "text-zinc-50");
    assert_eq!(tw!("text-zinc-700").as_str(), "text-zinc-700");
    assert_eq!(tw!("text-zinc-800").as_str(), "text-zinc-800");
    assert_eq!(tw!("text-zinc-900").as_str(), "text-zinc-900");
    assert_eq!(tw!("tracking-tight").as_str(), "tracking-tight");
    assert_eq!(tw!("transition").as_str(), "transition");
    assert_eq!(tw!("transition-colors").as_str(), "transition-colors");
    assert_eq!(tw!("transition-none").as_str(), "transition-none");
    assert_eq!(tw!("transition-opacity").as_str(), "transition-opacity");
    assert_eq!(tw!("user-select-auto").as_str(), "user-select-auto");
    assert_eq!(tw!("w-auto").as_str(), "w-auto");
    assert_eq!(tw!("w-full").as_str(), "w-full");
}

#[test]
fn accepts_every_generated_variant() {
    assert_eq!(tw!("active:flex").as_str(), "active:flex");
    assert_eq!(tw!("checked:flex").as_str(), "checked:flex");
    assert_eq!(tw!("disabled:flex").as_str(), "disabled:flex");
    assert_eq!(tw!("focus-visible:flex").as_str(), "focus-visible:flex");
    assert_eq!(tw!("hover:flex").as_str(), "hover:flex");
    assert_eq!(tw!("lg:flex").as_str(), "lg:flex");
    assert_eq!(tw!("md:flex").as_str(), "md:flex");
    assert_eq!(tw!("motion-reduce:flex").as_str(), "motion-reduce:flex");
    assert_eq!(tw!("motion-safe:flex").as_str(), "motion-safe:flex");
    assert_eq!(tw!("print:flex").as_str(), "print:flex");
    assert_eq!(tw!("xl:flex").as_str(), "xl:flex");
}
