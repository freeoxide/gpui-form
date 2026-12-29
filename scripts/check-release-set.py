import json
import os
import pathlib
import sys


def load_packages():
    packages = json.loads(pathlib.Path("metadata.json").read_text())["packages"]
    return {package["name"]: package for package in packages if package.get("publish") != []}


def order_errors(order, packages):
    if set(order) != set(packages):
        yield f"PUBLISH_SET membership mismatch: {sorted(set(order) ^ set(packages))}"
        return
    position = {name: index for index, name in enumerate(order)}
    for name in order:
        for dependency in packages[name]["dependencies"]:
            if dependency["req"] != "*" and position.get(dependency["name"], -1) > position[name]:
                yield f"PUBLISH_SET order: {name} precedes its dependency {dependency['name']}"


def version_errors(order, packages):
    versions = {name: packages[name]["version"] for name in order if name in packages}
    if len(set(versions.values())) != 1:
        yield f"release-set versions disagree: {versions}"
    for name, version in versions.items():
        for dependency in packages[name]["dependencies"]:
            if dependency["name"] in versions and dependency["req"] not in ("*", f"^{version}"):
                yield f"{name} requires {dependency['name']} {dependency['req']!r}; expected '^{version}'"


order = os.environ["PUBLISH_SET"].split()
packages = load_packages()
errors = [*order_errors(order, packages), *version_errors(order, packages)]
print("\n".join(errors) or "release set is consistent")
sys.exit(1 if errors else 0)
