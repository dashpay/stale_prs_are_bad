// Run the site's DOM builder in a Node test and return the text a reader sees.

export function renderText(render) {
  class Element {
    textContent = "";
    setAttribute() {}
    appendChild(node) { this.textContent += node.textContent; }
  }
  const doc = { createElement: () => new Element(), createTextNode: (textContent) => ({ textContent }) };
  const before = { Node: globalThis.Node, document: globalThis.document };
  globalThis.Node = Element;
  globalThis.document = doc;
  try {
    const view = render();
    return typeof view === "string" ? view : view.textContent;
  } finally {
    for (const [key, value] of Object.entries(before)) {
      if (value === undefined) delete globalThis[key];
      else globalThis[key] = value;
    }
  }
}
