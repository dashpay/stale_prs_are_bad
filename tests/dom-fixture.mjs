// Run the site's DOM builder in a Node test and return the text a reader sees.

export function renderTree(render) {
  class Element {
    textContent = "";
    children = [];
    attributes = {};
    constructor(tag) { this.tag = tag; }
    setAttribute(name, value) { this.attributes[name] = value; }
    appendChild(node) { this.children.push(node); this.textContent += node.textContent; }
  }
  const doc = { createElement: (tag) => new Element(tag), createTextNode: (textContent) => ({ textContent }) };
  const before = { Node: globalThis.Node, document: globalThis.document };
  globalThis.Node = Element;
  globalThis.document = doc;
  try {
    return render();
  } finally {
    for (const [key, value] of Object.entries(before)) {
      if (value === undefined) delete globalThis[key];
      else globalThis[key] = value;
    }
  }
}

export function renderText(render) {
  const view = renderTree(render);
  return typeof view === "string" ? view : view.textContent;
}
