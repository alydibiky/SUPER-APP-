import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import "@fontsource/ibm-plex-sans/400.css";
import "@fontsource/ibm-plex-sans/600.css";
import "@fontsource/ibm-plex-sans-arabic/400.css";
import "@fontsource/ibm-plex-sans-arabic/600.css";
import "./styles.css";
import { App } from "./App";
import { PhoneApp } from "./PhoneApp";

// ?phone: the phone app's screens (U5–U7); the phone shell will open the app this way
const phone = new URLSearchParams(location.search).has("phone");

createRoot(document.getElementById("root")!).render(
  <StrictMode>
    {phone ? <PhoneApp /> : <App />}
  </StrictMode>,
);
