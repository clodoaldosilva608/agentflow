import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import "@agentflow/design-system/tokens.css";
import { App } from "./App";
import "./styles.css";

const root = document.getElementById("root");
if (!root) throw new Error("elemento #root não encontrado");

createRoot(root).render(
  <StrictMode>
    <App />
  </StrictMode>,
);
