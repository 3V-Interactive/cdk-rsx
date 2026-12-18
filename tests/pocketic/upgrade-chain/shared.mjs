export function clients({baseline, previous, current}) {
  return [...new Set([baseline, previous, current].filter(Boolean))];
}

// The chain gate checks each hop against the previous hop's counts.
export function progress(retained, added, images) {
  return JSON.stringify({retained, added, total: retained + added, clients: images.length});
}

// Preserve the full descriptor comparison across the reviewed 0.1.5 Wire
// default change. The installed clients still use their original budgets.
function release(image, version) {
  const compat = image.manifest.canonicalBuild.compatibility;
  return compat.tooling.inputs.cli_version === version &&
    ['cdk-rsx', 'cdk-rsx-wire'].every(name =>
      compat.sdk_packages.some(pkg => pkg.name === name && pkg.version === version));
}

export function expectedDescriptor(baseline, next) {
  if (!release(baseline, '0.1.4') || !release(next, '0.1.5')) return baseline.descriptor;
  const expected = structuredClone(baseline.descriptor);
  function update(method, side) {
    if (method[side + 'Bytes'] === 400 * 1024 && method[side + 'Allocation'] === 64 * 1024 ** 2 &&
        method[side + 'Nodes'] === 9 * 1024 ** 2 && method[side + 'Depth'] === 64) {
      method[side + 'Bytes'] = 2 * 1024 ** 2;
      method[side + 'Allocation'] = 520 * 1024 ** 2;
      method[side + 'Nodes'] = 17 * 1024 ** 2;
    }
  }
  update(expected.constructor, 'request');
  for (const method of expected.methods) {
    update(method, 'request');
    update(method, 'response');
  }
  return expected;
}
