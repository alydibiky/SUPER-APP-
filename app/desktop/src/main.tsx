import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import "@fontsource/ibm-plex-sans/400.css";
import "@fontsource/ibm-plex-sans/600.css";
import "@fontsource/ibm-plex-sans-arabic/400.css";
import "@fontsource/ibm-plex-sans-arabic/600.css";
import "./styles.css";
import { App } from "./App";
import { MobileApp } from "./MobileApp";
import { AskBox } from "./AskBox";
import { isAskWindow } from "./shortcut";

// The phone build (`--mode phone`) and the ?phone preview show the phone app (U5–U7); the small ask box
// (Ctrl+Alt+Space, Ali's K1 + Q1) is its own window; everything else is the laptop app.
const phone = import.meta.env.MODE === "phone" || new URLSearchParams(location.search).has("phone");
const ask = isAskWindow();

createRoot(document.getElementById("root")!).render(
  <StrictMode>
    {ask ? <AskBox /> : phone ? <MobileApp /> : <App />}
  </StrictMode>,
);
