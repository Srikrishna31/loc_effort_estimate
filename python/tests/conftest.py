import pytest

from bb_loc_report import progress as progress_mod


@pytest.fixture(autouse=True)
def _reset_verbosity():
    """Every test starts and ends at the default (non-quiet, non-verbose)
    verbosity, since it's process-wide module state that would otherwise
    leak between tests.
    """
    progress_mod.set_verbosity(False, False)
    yield
    progress_mod.set_verbosity(False, False)
