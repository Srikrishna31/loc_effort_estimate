"""Config file loading (report_settings.yaml)."""
import yaml


def load_config(path: str) -> dict:
    with open(path) as f:
        return yaml.safe_load(f)
