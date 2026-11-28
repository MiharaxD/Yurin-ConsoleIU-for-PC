import { useTranslation } from "react-i18next";
import { ActionButton } from "../components/ActionButton";
import { Toggle } from "../components/Toggle";
import { definirConfig, definirTamanhoTexto, TAMANHOS_TEXTO, useConfig } from "./config";

// Acessibilidade: cada opção vira um atributo no <html> que ajusta os tokens globais (tokens.css).
export function AcessibilidadeConfig() {
  const { t } = useTranslation();
  const config = useConfig();
  return (
    <>
      <h2 className="secao-titulo">{t("config.acessibilidade")}</h2>
      <p className="secao-texto">{t("config.tamanhoTexto")}</p>
      <div className="acoes">
        {TAMANHOS_TEXTO.map((tamanho) => (
          <ActionButton
            key={tamanho}
            focusKey={`config-texto-${tamanho}`}
            estilo="secundaria"
            label={t(`config.tamanhos.${tamanho}`)}
            ativo={config.tamanhoTexto === tamanho}
            onSelect={() => void definirTamanhoTexto(tamanho)}
          />
        ))}
      </div>
      <Toggle label={t("config.negrito")} ligado={config.negrito} onChange={(v) => definirConfig("negrito", v)} />
      <Toggle
        label={t("config.reduzirMovimento")}
        ligado={config.reduzirMovimento}
        onChange={(v) => definirConfig("reduzirMovimento", v)}
      />
      <Toggle
        label={t("config.altoContraste")}
        ligado={config.altoContraste}
        onChange={(v) => definirConfig("altoContraste", v)}
      />
    </>
  );
}
