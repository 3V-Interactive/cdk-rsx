"""SDK web links pinned to the factory's reviewed submodule revision.

Update this pin with the gitlink and current documentation links; see README.md.
"""
from urllib.parse import quote


SDK_REPOSITORY = "https://github.com/Neutrinomic/cdk-rsx"
SDK_REVISION = "4af0ec83b12d107dfc9ac77462767faf2fe83959"


def sdk_url(path, *, directory=False):
    kind = "tree" if directory else "blob"
    return f"{SDK_REPOSITORY}/{kind}/{SDK_REVISION}/{quote(path, safe='/#')}"
