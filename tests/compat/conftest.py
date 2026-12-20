"""tests/compat 共通: ネイティブ未実装 (S5-PY 未マージの古いビルド) の機能を使うテストは xfail。"""
import pytest

from fast_jpoke import _native


def native_has(*paths: str) -> bool:
    for path in paths:
        obj = _native
        for part in path.split("."):
            obj = getattr(obj, part, None)
            if obj is None:
                return False
    return True


def needs_native(*paths: str):
    return pytest.mark.xfail(not native_has(*paths), run=False,
                             reason=f"ネイティブに {', '.join(paths)} が無い (S5-PY 未マージ)")


@pytest.fixture(scope="session")
def jpoke_data():
    """オラクル jpoke.data (読み取りのみ)。"""
    return pytest.importorskip("jpoke.data")
