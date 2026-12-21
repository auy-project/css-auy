#!/usr/bin/env python3
"""Valida registros `exclusion-evidence/1` sem inventar amostragem."""
from __future__ import annotations

import argparse
import json
import sys
from pathlib import Path
from typing import Any

SCHEMA = "exclusion-evidence/1"
FIELDS = (
    "schema", "task_id", "layer", "population", "assistive_tech", "level", "success",
    "time_ms", "errors", "assistance_needed", "steps_added", "barrier_codes", "baseline",
    "facilitator", "git_sha", "consent_ref", "status", "notes",
)
STATUSES = {"pass", "fail", "not_verified"}
LEVELS = {"E0", "E1", "E2", "E3", "E4"}


def validate(raw: Any, source: str = "") -> tuple[list[dict[str, str]], dict[str, Any]]:
    """Return (errors, summary); not_verified is an honest state, never an error."""
    errors: list[dict[str, str]] = []
    prefix = f"{source}: " if source else ""

    def issue(code: str, message: str, hint: str) -> None:
        errors.append({
            "code": code,
            "message": prefix + message,
            "reproduce": f"python3 tools/semantic_evidence.py validate {source or 'FILE.json'}",
            "hint": hint,
            "retryable": "false",
        })

    if not isinstance(raw, dict):
        issue("evidence.schema", "evidência deve ser objeto JSON", f"use o schema {SCHEMA}")
        return errors, {}
    if raw.get("schema") != SCHEMA:
        issue("evidence.schema", f"schema={raw.get('schema')!r}; esperado {SCHEMA!r}",
              f"declare schema: {SCHEMA}")
    missing = [key for key in FIELDS if key not in raw]
    if missing:
        issue("evidence.fields", f"campos ausentes: {', '.join(missing)}",
              "declare todos os campos; não deixe o validador inventar amostragem")
    status = raw.get("status")
    if status not in STATUSES:
        issue("evidence.status", f"status={status!r} fora de {sorted(STATUSES)}",
              "use pass, fail ou not_verified")
    for key in ("task_id", "layer", "population", "assistive_tech", "facilitator",
                "consent_ref", "git_sha"):
        value = raw.get(key)
        if not isinstance(value, str) or not value:
            issue("evidence.type", f"{key} deve ser string não vazia",
                  "identifique a tarefa, camada, população e referências opacas")
    if raw.get("level") not in LEVELS:
        issue("evidence.level", f"level={raw.get('level')!r} fora de {sorted(LEVELS)}",
              "declare o nível E0–E4 observado")
    for key in ("time_ms", "errors", "assistance_needed", "steps_added"):
        value = raw.get(key)
        if not isinstance(value, int) or isinstance(value, bool) or value < 0:
            issue("evidence.type", f"{key}={value!r} deve ser inteiro >= 0",
                  "meça o valor ou use 0 quando nada foi observado")
    if not isinstance(raw.get("success"), bool):
        issue("evidence.type", "success deve ser booleano", "registre o resultado observado")
    codes = raw.get("barrier_codes")
    if not isinstance(codes, list) or any(not isinstance(c, str) or not c for c in codes):
        issue("evidence.type", "barrier_codes deve ser lista de strings não vazias",
              "nomeie as barreiras ou use []")
    baseline = raw.get("baseline")
    if not isinstance(baseline, dict) or not isinstance(baseline.get("version"), str) \
            or not isinstance(baseline.get("success"), bool):
        issue("evidence.type", "baseline deve ser {version, success}",
              "informe a versão de linha de base e o sucesso observado")
    if status in {"pass", "fail"} and raw.get("level") == "E0":
        issue("evidence.level", "pass/fail exige nível E1–E4 com amostragem nomeada",
              "não marque pass/fail sem participante/facilitador reais")
    return errors, {
        "schema": SCHEMA,
        "status": status,
        "task_id": raw.get("task_id"),
        "layer": raw.get("layer"),
        "level": raw.get("level"),
        "population": raw.get("population"),
        "assistive_tech": raw.get("assistive_tech"),
        "gate": "not_verified" if status == "not_verified" else "observed",
    }


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("command", nargs="?", default="validate", choices=("validate",))
    parser.add_argument("files", nargs="*")
    parser.add_argument("--json", action="store_true", help="emit envelope JSON")
    args = parser.parse_args(argv)
    files = args.files
    if not files:
        files = [str(p) for p in sorted(Path("docs/evidence/semantic").glob("*.json"))]
    errors: list[dict[str, str]] = []
    summaries: list[dict[str, Any]] = []
    not_verified = 0
    for path in files:
        try:
            raw = json.loads(Path(path).read_text(encoding="utf-8"))
        except FileNotFoundError:
            errors.append({"code": "io.not_found", "message": f"arquivo não encontrado: {path}",
                           "reproduce": f"python3 tools/semantic_evidence.py validate {path}",
                           "hint": "verifique o caminho", "retryable": "false"})
            continue
        except json.JSONDecodeError as exc:
            errors.append({"code": "evidence.invalid_json", "message": f"JSON inválido em {path}: {exc.msg}",
                           "reproduce": f"python3 tools/semantic_evidence.py validate {path}",
                           "hint": "corrija o JSON", "retryable": "false"})
            continue
        found, summary = validate(raw, path)
        errors.extend(found)
        if not found:
            summaries.append(summary)
            if summary["status"] == "not_verified":
                not_verified += 1
    warnings = [
        {"code": "evidence.not_verified",
         "message": f"{s.get('task_id')}: amostragem humana pendente; gate not_verified",
         "reproduce": "python3 tools/semantic_evidence.py validate",
         "hint": "amostragem com pessoas e tecnologia assistiva continua obrigatória",
         "retryable": "false"}
        for s in summaries if s["status"] == "not_verified"
    ]
    if args.json:
        envelope = {
            "success": not errors,
            "command": "semantic_evidence",
            "data": {"valid": len(summaries), "not_verified": not_verified,
                     "evidence": summaries, "errors": errors},
            "error": errors[0] if errors else None,
            "warnings": warnings,
        }
        print(json.dumps(envelope, ensure_ascii=False, separators=(",", ":")))
    else:
        for e in errors:
            print(f"ERROR {e['message']}")
        for w in warnings:
            print(f"NOT_VERIFIED {w['message']}")
        print(f"{len(errors)} erro(s), {not_verified} not_verified")
    return 2 if errors else 0


if __name__ == "__main__":
    raise SystemExit(main())
