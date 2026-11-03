"""SDK web links pinned to the factory's reviewed submodule revision.

Update this pin with the gitlink and current documentation links; see README.md.
"""
from urllib.parse import quote


SDK_REPOSITORY = "https://github.com/Neutrinomic/cdk-rsx"
SDK_REVISION = "7500a65998c1e8798822a7af94905444d2ae5213"


def sdk_url(path, *, directory=False):
    kind = "tree" if directory else "blob"
    return f"{SDK_REPOSITORY}/{kind}/{SDK_REVISION}/{quote(path, safe='/#')}"
