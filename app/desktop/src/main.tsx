import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import "@fontsource/ibm-plex-sans/400.css";
import "@fontsource/ibm-plex-sans/600.css";
import "@fontsource/ibm-plex-sans-arabic/400.css";
import "@fontsource/ibm-plex-sans-arabic/600.css";
import "./styles.css";
import { App } from "./App";
import { MobileApp } from "./MobileApp";

// The phone build (and the ?phone preview) shows the phone app; everything else is the laptop app.
const phone = import.meta.env.MODE === "phone" || new URLSearchParams(location.search).has("phone");

createRoot(document.getElementById("root")!).render(
  <StrictMode>
    {phone ? <MobileApp /> : <App />}
  </StrictMode>,
);
