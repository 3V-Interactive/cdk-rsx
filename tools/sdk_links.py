"""SDK web links pinned to the factory's reviewed submodule revision.

Update this pin with the gitlink and current documentation links; see README.md.
"""
from urllib.parse import quote


SDK_REPOSITORY = "https://github.com/Neutrinomic/cdk-rsx"
SDK_REVISION = "d1db2f1b2e2e3a6d98bb0f248a5022d1e1c62567"


def sdk_url(path, *, directory=False):
    kind = "tree" if directory else "blob"
    return f"{SDK_REPOSITORY}/{kind}/{SDK_REVISION}/{quote(path, safe='/#')}"
