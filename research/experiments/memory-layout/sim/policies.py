"""Three geometry controls; allocation metadata and lifecycle rules are shared."""
from dataclasses import dataclass

REGION = 65_536


def round_up(value, alignment):
    return (value + alignment - 1) // alignment * alignment


@dataclass(frozen=True)
class Policy:
    name: str
    description: str

    def segment_size(self, stride, pool):
        if stride > REGION:
            return stride
        if self.name == 'dense' or self.name == 'hybrid' and pool == 'tree':
            return REGION
        return 4096 if stride <= 1024 else (16_384 if stride <= 8192 else REGION)

    def alignment(self, capacity):
        return REGION if capacity >= REGION else 8


POLICIES = {p.name: p for p in (
    Policy('dense', 'Shared absolute-aligned 64 KiB size-class segments'),
    Policy('segmented', 'Shared sequential 4/16 KiB segments; aligned large segments'),
    Policy('hybrid', 'Dense declared tree nodes, shared small segments otherwise'),
)}


def policy_named(name):
    try:
        return POLICIES[name]
    except KeyError as error:
        raise ValueError(f"policy must be one of {', '.join(POLICIES)}") from error
