#!/usr/bin/env python3
"""Extract the 17-section Appendix B acceptance matrix to JSON.

Only sections 1..17 are part of the matrix. The trailing "Znane słabe punkty"
checklist and the five threshold checkboxes are intentionally excluded.
"""
from __future__ import annotations

import json
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
DOC = ROOT / "docs" / "sharding-todo.md"
OUT = ROOT / "docs" / "appendix-b-matrix.json"


def clean(text: str) -> str:
    return re.sub(r"\s+", " ", text.strip()).rstrip(".")


def main() -> None:
    source = DOC.read_text(encoding="utf-8")
    appendix = source[source.index("## Appendix B") :]
    appendix = appendix[: appendix.index("## Znane słabe punkty")]

    section: int | None = None
    title = ""
    records: list[dict] = []
    per_section: dict[int, int] = {}
    thresholds = 0

    for line in appendix.splitlines():
        heading = re.match(r"^### (\d+)\. (.+)$", line)
        if heading:
            section = int(heading.group(1))
            title = heading.group(2).strip()
            continue
        if not line.startswith("- [ ] "):
            continue

        raw = clean(line[6:])
        if section is None:
            # The five global gate thresholds are part of Appendix B's 219
            # checkboxes but are not one of the 17 feature sections.
            thresholds += 1
            records.append(
                {
                    "id": f"gate-{thresholds:03d}",
                    "kind": "threshold",
                    "section": None,
                    "section_title": "Progi gate",
                    "name": raw,
                    "description": raw,
                    "functional": False,
                    "performance": True,
                    "surface": "gate",
                    "expected": "gate_threshold",
                    "status": "pending",
                    "evidence": [],
                }
            )
            continue
        name = clean(raw.split(" — ", 1)[0]).replace("`", "")
        per_section[section] = per_section.get(section, 0) + 1
        functional = section in (1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 16)
        performance = "F/P" in raw or section == 17
        if section == 15:
            surface = "regression"
        elif section == 14:
            surface = "http"
        elif section == 17:
            surface = "performance"
        else:
            surface = "api"

        records.append(
            {
                "id": f"s{section:02d}-{per_section[section]:03d}",
                "kind": "item",
                "section": section,
                "section_title": title,
                "name": name,
                "description": raw,
                "functional": functional,
                "performance": performance,
                "surface": surface,
                "expected": "parity_or_typed_error",
                "status": "pending",
                "evidence": [],
            }
        )

    assert len(records) == 219, f"expected 219 matrix records, got {len(records)}"
    assert len(per_section) == 17, f"expected 17 sections, got {len(per_section)}"
    assert thresholds == 5, f"expected 5 gate thresholds, got {thresholds}"
    assert len({row["id"] for row in records}) == 219
    expected_per_section = {
        1: 10, 2: 8, 3: 5, 4: 21, 5: 19, 6: 5, 7: 12, 8: 16, 9: 10,
        10: 12, 11: 14, 12: 12, 13: 9, 14: 30, 15: 8, 16: 10, 17: 13,
    }
    assert per_section == expected_per_section, (
        f"section drift: expected {expected_per_section}, got {per_section}"
    )

    OUT.write_text(
        json.dumps(
            {
                "source": "docs/sharding-todo.md#appendix-b",
                "total": len(records),
                "sections": len(per_section),
                "thresholds": thresholds,
                "per_section": {str(k): v for k, v in sorted(per_section.items())},
                "items": records,
            },
            ensure_ascii=False,
            indent=2,
        )
        + "\n",
        encoding="utf-8",
    )


if __name__ == "__main__":
    main()
