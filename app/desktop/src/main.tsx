import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import "@fontsource/ibm-plex-sans/400.css";
import "@fontsource/ibm-plex-sans/600.css";
import "@fontsource/ibm-plex-sans-arabic/400.css";
import "@fontsource/ibm-plex-sans-arabic/600.css";
import "./styles.css";
import { App } from "./App";
import { PhoneApp } from "./PhoneApp";
import { AskBox } from "./AskBox";
import { isAskWindow } from "./shortcut";

// ?phone: the phone app's screens (U5–U7); the phone shell will open the app this way
const phone = new URLSearchParams(location.search).has("phone");
// the small ask box (Ctrl+Alt+Space, Ali's K1 + Q1): its own window
const ask = isAskWindow();

createRoot(document.getElementById("root")!).render(
  <StrictMode>
    {ask ? <AskBox /> : phone ? <PhoneApp /> : <App />}
  </StrictMode>,
);
