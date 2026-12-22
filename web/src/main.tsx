import { render } from "preact";
import { App } from "./app.tsx";
import "./styles/app.css";

const root = document.querySelector("#app");
if (root === null) {
  throw new Error("index.html has no #app element");
}
render(<App />, root);
