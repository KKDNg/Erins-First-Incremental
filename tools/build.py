"""Rebuild index.html from src/template.html and src/parts.js."""
from pathlib import Path
root = Path(__file__).resolve().parent.parent
t = (root / "src/template.html").read_text(encoding="utf-8")
(root / "index.html").write_text(t.replace("/*PARTS*/", (root / "src/parts.js").read_text(encoding="utf-8")), encoding="utf-8")
print("Built index.html")
