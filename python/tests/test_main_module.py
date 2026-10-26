import importlib


class TestMainModule:
    def test_module_imports_main_without_invoking_it(self):
        # __main__.py only calls main() under `if __name__ == "__main__"`,
        # which is False when imported as a submodule (as here) -- this
        # just exercises the `from . import main` line itself.
        mod = importlib.import_module("bb_loc_report.__main__")
        assert mod.main is not None
