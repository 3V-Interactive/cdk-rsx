export function clients({baseline, previous, current}) {
  return [...new Set([baseline, previous, current].filter(Boolean))];
}

// The chain gate checks each hop against the previous hop's counts.
export function progress(retained, added, images) {
  return JSON.stringify({retained, added, total: retained + added, clients: images.length});
}
