import { useTranslation } from "react-i18next";
import { useFocusable } from "@noriginmedia/norigin-spatial-navigation";
import { AppWindow, House } from "lucide-react";
import { confirmar, tocar } from "../feedback/sons";
import { alternarParaJanela, type JanelaAberta } from "../library/api";

export const chaveDaJanela = (id: number) => `janela-${id}`;

// Seletor de janelas (como o Alt+Tab): abre ao segurar o Guia. A lista vem da mais à frente para a
// mais atrás; o foco começa na segunda, como no Alt+Tab, para um toque em A voltar à anterior.
export function SeletorJanelas({ janelas }: { janelas: JanelaAberta[] }) {
  const { t } = useTranslation();
  return (
    <nav className="menu-acoes menu-janelas" aria-label={t("menuRapido.trocarJanela")}>
      <span className="menu-rotulo">{t("menuRapido.trocarJanela")}</span>
      {janelas.map((janela) => (
        <ItemJanela key={janela.id} janela={janela} />
      ))}
    </nav>
  );
}

function ItemJanela({ janela }: { janela: JanelaAberta }) {
  const { t } = useTranslation();
  const yurin = janela.id === 0;
  const selecionar = () => {
    confirmar();
    void alternarParaJanela(janela.id);
  };
  const { ref, focused, focusSelf } = useFocusable({
    focusKey: chaveDaJanela(janela.id),
    onEnterPress: selecionar,
    onFocus: () => {
      tocar("mover");
      ref.current?.scrollIntoView({ block: "nearest", behavior: "smooth" });
    },
  });

  return (
    <button
      ref={ref}
      type="button"
      tabIndex={-1}
      className={["action", "secundaria", "janela-item", focused && "focused"].filter(Boolean).join(" ")}
      onMouseEnter={() => focusSelf()}
      onClick={selecionar}
    >
      {yurin ? <House aria-hidden /> : <AppWindow aria-hidden />}
      <span className="janela-texto">
        <span className="janela-titulo">{yurin ? t("menuRapido.yurin") : janela.titulo}</span>
        {!yurin && <span className="janela-app">{janela.app}</span>}
      </span>
    </button>
  );
}
