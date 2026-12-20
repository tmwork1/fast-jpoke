"""fast-jpoke: jpoke の Rust + PyO3 移植。"""
from fast_jpoke._native import version

__version__ = version()

__all__ = ["version", "__version__"]
