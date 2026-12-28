"""JSON-Paketmetadaten ohne mehrdeutige Feldnamen lesen."""

import json


def read_json(raw, context):
    def unique_keys(pairs):
        result = {}
        for key, value in pairs:
            if key in result:
                raise ValueError(f"{context}: Doppeltes JSON-Feld: {key}")
            result[key] = value
        return result

    return json.loads(raw, object_pairs_hook=unique_keys)
