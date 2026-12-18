import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {test} from 'node:test';
import {runInNewContext} from 'node:vm';

// Execute the shipped widget, including the SVG renderer and inspector click
// handler. Only the DOM surface used by the graph tab needs a host here.
const script = ['shared', 'takt'].map(name =>
  readFileSync(new URL(`../src/view/${name}.js`, import.meta.url), 'utf8')).join('\n');

class Element {
  constructor(tag) { this.tag = tag; }
  children = [];
  dataset = {};
  style = {setProperty() {}};
  classList = {add() {}, toggle() {}};
  clientWidth = 1600;
  clientHeight = 400;
  append(...items) { this.children.push(...items); }
  replaceChildren(...items) { this.children = items; }
  setAttribute(name, value) { this[name] = value; }
  add(option) { this.append(option); }
  focus() {}
  *elements() {
    yield this;
    for (const child of this.children) if (child instanceof Element) yield* child.elements();
  }
  querySelector(selector) {
    assert.equal(selector, '.tk-pick select');
    return [...this.elements()].find(e => e.tag === 'select');
  }
}

function render(recorded, width) {
  const edge = (kind, target, label = kind) => ({kind, target, label});
  // Deliberately use the same display label for all three returns. Layout
  // must use the structural outcome even when the display text is ambiguous.
  const join = returnKind => ({...edge('Join', 'Fork'), returnKind, selected: recorded});
  const step = (name, kind, ...edges) => ({name, label: name, kind, edges, details: []});
  const nodes = [
    step('Fork', 'Parallel', edge('Branch', 'Charge'), edge('Branch', 'Denied'), edge('Next', 'Settle')),
    step('Charge', 'Remote', edge('Next', 'Paid'), join('possibleFailure')),
    step('Paid', 'Succeed', join('success')),
    step('Denied', 'Fail', join('failure')),
    step('Settle', 'Succeed'),
  ];
  const snapshot = {
    workflows: [{id: 'payment', version: 1, start: 'Fork', nodes}], links: [], checkpoints: [],
    recording: recorded ? {id: 7, status: 'Failed', updatedAt: 1, visits: [], current: [], events: []} : undefined,
  };
  const root = new Element('main');
  root.clientWidth = width;
  const document = {
    documentElement: new Element('html'),
    getElementById: id => id === 'root' ? root : {textContent: JSON.stringify(snapshot)},
    createElement: tag => new Element(tag),
    createElementNS: (_, tag) => new Element(tag),
  };
  runInNewContext(script, {document, Option: Element, ResizeObserver: class { observe() {} }});
  return root;
}

for (const recorded of [false, true]) {
  test(`${recorded ? 'recording' : 'design'} only folds successful joins onto the normal continuation`, () => {
    for (const width of [400, 960]) {
      const root = render(recorded, width);
      const elements = tag => [...root.elements()].filter(e => e.tag === tag);
      const connections = () => elements('title').map(t => t.textContent.split(' · ')[0]).sort();
      const expected = ['Charge → Paid', 'Fork → Charge', 'Fork → Denied', 'Paid → Settle'];
      assert.deepEqual(connections(), expected);
      elements('button').find(b => b.title?.startsWith('Denied ·')).onclick();
      assert.equal(elements('h2')[0].children[0], 'Denied');
      assert.deepEqual(connections(), expected);
      // The inspector still exposes the structural return to the fork.
      elements('button').find(b => b.className === 'link').onclick();
      assert.equal(elements('h2')[0].children[0], 'Fork');
    }
  });
}
