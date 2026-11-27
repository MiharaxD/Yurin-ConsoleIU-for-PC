import { useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { FocusContext, setFocus, useFocusable } from "@noriginmedia/norigin-spatial-navigation";
import { Check, Settings2, Speaker } from "lucide-react";
import { ActionButton } from "../../components/ActionButton";
import { Slider } from "../../components/Slider";
import { Toggle } from "../../components/Toggle";
import {
  abrirConfiguracaoWindows,
  definirMudo,
  definirSaida,
  definirVolume,
  estadoAudio,
  type EstadoAudio,
} from "../../library/api";
import { avisar, textoDoErro } from "../../library/store";
import { focarInicial } from "../../navigation/telas";

// Áudio: volume e mudo da saída padrão e troca da saída (TV, fone, caixa).
export function SistemaAudio() {
  const { t } = useTranslation();
  const { ref, focusKey } = useFocusable({ focusKey: "sistema-audio", saveLastFocusedChild: true });
  const [estado, setEstado] = useState<EstadoAudio | null>(null);
  const gravando = useRef<Promise<unknown>>(Promise.resolve());

  const carregar = () => estadoAudio().then(setEstado, (erro) => avisar(textoDoErro(erro)));

  useEffect(() => {
    void carregar().then(() => focarInicial(() => setFocus("audio-volume")));
  }, []);

  // As mudanças de volume vão em fila: segurar a direção não embaralha a ordem das chamadas.
  const mudarVolume = (volume: number) => {
    setEstado((e) => (e ? { ...e, volume } : e));
    gravando.current = gravando.current.then(() => definirVolume(volume)).catch((erro) => avisar(textoDoErro(erro)));
  };

  const mudarMudo = async (mudo: boolean) => {
    try {
      await definirMudo(mudo);
      setEstado((e) => (e ? { ...e, mudo } : e));
    } catch (erro) {
      avisar(textoDoErro(erro));
    }
  };

  const escolherSaida = async (id: string, nome: string) => {
    try {
      await definirSaida(id);
      await carregar();
      avisar(t("sistema.audio.saidaEscolhida", { nome }));
    } catch (erro) {
      avisar(textoDoErro(erro));
    }
  };

  const semSaida = estado !== null && estado.volume === null;

  return (
    <FocusContext.Provider value={focusKey}>
      <section ref={ref} className="page formulario">
        <header className="page-header">
          <div>
            <h1>{t("sistema.audio.titulo")}</h1>
            <p>{t("sistema.audio.explicacao")}</p>
          </div>
        </header>

        {semSaida && <p className="secao-texto">{t("sistema.audio.semSaida")}</p>}
        <Slider
          focusKey="audio-volume"
          label={t("sistema.audio.volume")}
          valor={estado?.volume ?? 0}
          texto={`${estado?.volume ?? 0}%`}
          disabled={!estado || semSaida}
          onChange={mudarVolume}
        />
        <Toggle label={t("sistema.audio.mudo")} ligado={estado?.mudo ?? false} onChange={(v) => void mudarMudo(v)} />

        <h2 className="secao-titulo">{t("sistema.audio.saidas")}</h2>
        <div className="acoes">
          {estado?.saidas.map((saida) => (
            <ActionButton
              key={saida.id}
              estilo="secundaria"
              ativo={saida.padrao}
              label={saida.nome || t("sistema.audio.semNome")}
              icon={saida.padrao ? <Check /> : <Speaker />}
              onSelect={() => void escolherSaida(saida.id, saida.nome)}
            />
          ))}
        </div>

        <h2 className="secao-titulo">{t("sistema.maisOpcoes")}</h2>
        <div className="acoes">
          <ActionButton
            estilo="secundaria"
            label={t("sistema.abrirNoWindows")}
            icon={<Settings2 />}
            onSelect={() => void abrirConfiguracaoWindows("som").catch((e) => avisar(textoDoErro(e)))}
          />
        </div>
      </section>
    </FocusContext.Provider>
  );
}
