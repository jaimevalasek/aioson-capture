import "./styles/tokens.css";
import "./styles/base.css";
import "./styles/shell.css";
import "./styles/chrome.css";
import "./styles/capture.css";
import "./styles/workspace.css";
import "./styles/viewer.css";
import "./styles/editor.css";
import "./styles/account.css";

import { mountApp } from "./app";

const root = document.querySelector<HTMLElement>("#app");

if (root === null) {
  throw new Error("A raiz #app não foi encontrada.");
}

void mountApp(root);
