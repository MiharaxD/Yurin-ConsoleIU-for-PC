import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { TABS, type TabId } from "../navigation/tabs";

type Props = {
  current: TabId;
  onChange: (tab: TabId) => void;
};

function useClock() {
  const [now, setNow] = useState(() => new Date());
  useEffect(() => {
    const id = setInterval(() => setNow(new Date()), 15_000);
    return () => clearInterval(id);
  }, []);
  return now.toLocaleTimeString("pt-BR", { hour: "2-digit", minute: "2-digit" });
}

// Abas trocadas por LB/RB (ou Q/E) de qualquer tela; com mouse, por clique.
export function TopBar({ current, onChange }: Props) {
  const { t } = useTranslation();
  const clock = useClock();

  return (
    <header className="topbar">
      <nav className="tabs" role="tablist">
        {TABS.map((tab) => (
          <button
            key={tab.id}
            type="button"
            role="tab"
            tabIndex={-1}
            aria-selected={tab.id === current}
            aria-label={t(`abas.${tab.id}`)}
            className="tab"
            onClick={() => onChange(tab.id)}
          >
            {tab.id === "configuracoes" ? <span className="tab-icon">{tab.icon}</span> : t(`abas.${tab.id}`)}
          </button>
        ))}
      </nav>
      <span className="clock">{clock}</span>
    </header>
  );
}
