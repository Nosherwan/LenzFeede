import React from "react";
import ReactDOM from "react-dom/client";
import App from "./App";
import { initAccent } from "./features/theme/useAccent";
import { initTheme } from "./features/theme/useTheme";
import "./styles/variables.css";
import "./styles/base.css";
import "./styles/animations.css";

initTheme();
initAccent();

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>
    <App />
  </React.StrictMode>,
);
