import { useEffect, useState } from "react";
import { LoaderCircle } from "lucide-react";
import { AppShell } from "./components/AppShell";
import { SetupWizard } from "./features/setup/SetupWizard";
import { getSettings } from "./lib/native";
import type { AppSettings } from "./lib/types";

export default function App() {
  const [settings, setSettings] = useState<AppSettings | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    getSettings().then(setSettings).catch(() => setError("GrantOrbit could not open its local settings."));
  }, []);

  useEffect(() => {
    if (!settings) return;
    const media = window.matchMedia("(prefers-color-scheme: dark)");
    const apply = () => {
      const resolved = settings.theme === "system" ? (media.matches ? "dark" : "light") : settings.theme;
      document.documentElement.dataset.theme = resolved;
      document.documentElement.style.colorScheme = resolved;
    };
    apply();
    media.addEventListener("change", apply);
    return () => media.removeEventListener("change", apply);
  }, [settings?.theme]);

  if (error) {
    return <main className="fatal-state"><div className="brand-mark">GO</div><h1>GrantOrbit needs attention</h1><p>{error}</p></main>;
  }

  if (!settings) {
    return <main className="loading-state"><LoaderCircle className="spin" size={26} /><span>Opening GrantOrbit…</span></main>;
  }

  if (!settings.setupComplete) {
    return <SetupWizard initialSettings={settings} onComplete={setSettings} />;
  }

  return <AppShell settings={settings} onSettingsChange={setSettings} />;
}
