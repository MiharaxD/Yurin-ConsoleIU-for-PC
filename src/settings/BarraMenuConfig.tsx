import { useTranslation } from "react-i18next";
import { ChevronLeft, ChevronRight } from "lucide-react";
import { ActionButton } from "../components/ActionButton";
import { Toggle } from "../components/Toggle";
import { definirBarra, ITENS_FIXOS, useConfig, type ItemBarra } from "./config";

/** Nome de cada atalho, o mesmo do menu rápido. */
const NOMES: Record<ItemBarra, string> = {
  voltar: "menuRapido.voltar",
  yurin: "menuRapido.abrirYurin",
  janelas: "menuRapido.trocarJanela",
  teclado: "menuRapido.teclado",
  mudo: "menuRapido.silenciar",
};

// Personaliza a barra de atalhos do menu rápido: mostrar ou ocultar cada item e mudar a ordem.
// O menu rápido relê a config a cada abertura.
export function BarraMenuConfig() {
  const { t } = useTranslation();
  const { barra } = useConfig();

  const mover = (indice: number, passo: -1 | 1) => {
    const ordem = [...barra.ordem];
    [ordem[indice], ordem[indice + passo]] = [ordem[indice + passo], ordem[indice]];
    void definirBarra({ ...barra, ordem });
  };

  const mostrar = (item: ItemBarra, visivel: boolean) =>
    void definirBarra({
      ...barra,
      ocultos: visivel ? barra.ocultos.filter((i) => i !== item) : [...barra.ocultos, item],
    });

  return (
    <>
      <h2 className="secao-titulo">{t("config.barraMenu")}</h2>
      <p className="secao-texto">{t("config.barraMenuTexto")}</p>
      {barra.ordem.map((item, indice) => {
        const nome = t(NOMES[item]);
        return (
          <div key={item} className="linha-barra">
            {ITENS_FIXOS.includes(item) ? (
              <span className="toggle linha-barra-fixo">{t("config.sempreVisivel", { item: nome })}</span>
            ) : (
              <Toggle
                focusKey={`config-barra-${item}`}
                label={t("config.mostrarItem", { item: nome })}
                ligado={!barra.ocultos.includes(item)}
                onChange={(v) => mostrar(item, v)}
              />
            )}
            <ActionButton
              focusKey={`config-barra-${item}-esquerda`}
              estilo="secundaria"
              soIcone
              label={t("config.moverEsquerda", { item: nome })}
              icon={<ChevronLeft />}
              disabled={indice === 0}
              onSelect={() => mover(indice, -1)}
            />
            <ActionButton
              focusKey={`config-barra-${item}-direita`}
              estilo="secundaria"
              soIcone
              label={t("config.moverDireita", { item: nome })}
              icon={<ChevronRight />}
              disabled={indice === barra.ordem.length - 1}
              onSelect={() => mover(indice, 1)}
            />
          </div>
        );
      })}
    </>
  );
}
