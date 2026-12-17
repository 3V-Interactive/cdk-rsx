// Labels and reply codes match proof/notices.rs. The graph supplies the
// expectations. Read state back independently after every update.
export async function seed({baseline, call, observeGraph}) {
  const texts = [
    ['Bridge', 'Works'], ['  ', 'Works'], ['Bridge', '\t'],
    ['x'.repeat(97), 'Works'], ['Bridge', 'x'.repeat(513)],
    ['x'.repeat(96), 'x'.repeat(512)],
  ];
  await observeGraph({
    // Keep the longer history from challenge_alternate_prefixes. After
    // publishing both 1 and 2, the next append must return index 2.
    actions: [[1, 1], [1, 0], [1, 0], [2, 4], [2, 0], [3, 5]],
    async project() {
      const last = await call(baseline, 'last_notice');
      const {ok: page} = await call(baseline, 'history_page', 0n, 1);
      return [Number(last), Number(page.log_length)];
    },
    async step([number, text]) {
      const [road, reason] = texts[text];
      const result = await call(baseline, 'publish', {number: BigInt(number), road, reason});
      if ('ok' in result) return {kind: 'commit', reply: [Number(result.ok)]};
      if (result.err.tag !== 'App') throw new Error(result.err.tag);
      const code = {InvalidNotice: 1, NumberAlreadyUsed: 2}[result.err.value.tag];
      return {kind: 'refusal', reply: [code]};
    },
  });
}
