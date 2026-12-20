import sys
from pathlib import Path

# `tests.diff` をパッケージとして import できるようにリポジトリ直下を追加
sys.path.insert(0, str(Path(__file__).resolve().parent.parent))
