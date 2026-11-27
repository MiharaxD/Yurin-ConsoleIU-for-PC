import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { FocusContext, setFocus, useFocusable } from "@noriginmedia/norigin-spatial-navigation";
import { Check, Monitor as IconeMonitor, Settings2, Undo2 } from "lucide-react";
import { ActionButton } from "../../components/ActionButton";
import { Toggle } from "../../components/Toggle";
import {
  abrirConfiguracaoWindows,
  aplicarModo,
  definirHdr,
  manterModo,
  monitores as lerMonitores,
  reverterModo,
  type ModoTela,
  type Monitor,
} from "../../library/api";
import { avisar, textoDoErro } from "../../library/store";
import { focarInicial } from "../../navigation/telas";

/** Igual ao prazo do núcleo (`PRAZO_CONFIRMAR`): sem confirmação, o modo volta sozinho. */
const PRAZO_SEGUNDOS = 15;

type Pendente = { token: number; restante: number };

const mesmaResolucao = (a: ModoTela, b: ModoTela) => a.largura === b.largura && a.altura === b.altura;

// Tela: resolução, taxa de atualização e HDR por monitor. Toda troca pede confirmação (como no Windows).
export function SistemaTela() {
  const { t } = useTranslation();
  const { ref, focusKey } = useFocusable({ focusKey: "sistema-tela", saveLastFocusedChild: true });
  const [monitores, setMonitores] = useState<Monitor[] | null>(null);
  const [escolhido, setEscolhido] = useState(0);
  const [pendente, setPendente] = useState<Pendente | null>(null);

  const carregar = () => lerMonitores().then(setMonitores, (erro) => avisar(textoDoErro(erro)));

  useEffect(() => {
    void carregar().then(() => focarInicial(() => setFocus("tela-resolucao-atual")));
  }, []);

  // Contagem regressiva: no fim o núcleo já voltou ao modo anterior; só relê a lista.
  useEffect(() => {
    if (!pendente) return;
    if (pendente.restante <= 0) {
      setPendente(null);
      avisar(t("sistema.tela.revertido"));
      void carregar().then(() => setFocus("tela-resolucao-atual"));
      return;
    }
    const id = setTimeout(() => setPendente((p) => p && { ...p, restante: p.restante - 1 }), 1000);
    return () => clearTimeout(id);
  }, [pendente]);

  const pendenteAberto = pendente !== null;
  useEffect(() => {
    if (pendenteAberto) setFocus("tela-manter");
  }, [pendenteAberto]);

  const monitor = monitores?.[escolhido];

  const aplicar = async (modo: ModoTela) => {
    if (!monitor || pendente) return;
    if (mesmaResolucao(modo, monitor.atual) && modo.hz === monitor.atual.hz) return;
    try {
      const token = await aplicarModo(monitor.id, modo);
      setPendente({ token, restante: PRAZO_SEGUNDOS });
      await carregar();
    } catch (erro) {
      avisar(textoDoErro(erro));
    }
  };

  const confirmar = async (manter: boolean) => {
    if (!pendente) return;
    const { token } = pendente;
    setPendente(null);
    try {
      if (manter) await manterModo(token);
      else await reverterModo(token);
      avisar(t(manter ? "sistema.tela.mantido" : "sistema.tela.revertido"));
    } catch (erro) {
      avisar(textoDoErro(erro));
    }
    await carregar();
    setFocus("tela-resolucao-atual");
  };

  const mudarHdr = async (ligado: boolean) => {
    if (!monitor) return;
    try {
      await definirHdr(monitor.id, ligado);
      await carregar();
    } catch (erro) {
      avisar(textoDoErro(erro));
    }
  };

  // Resoluções sem repetição (do maior para o menor) e as taxas da resolução atual.
  const resolucoes = monitor
    ? monitor.modos.filter((m, i, todos) => todos.findIndex((x) => mesmaResolucao(x, m)) === i)
    : [];
  const taxas = monitor ? monitor.modos.filter((m) => mesmaResolucao(m, monitor.atual)) : [];
  // Ao trocar a resolução, mantém a taxa atual se existir; senão, a maior.
  const modoPara = (r: ModoTela): ModoTela => {
    const mesmaTaxa = monitor?.modos.find((m) => mesmaResolucao(m, r) && m.hz === monitor.atual.hz);
    return mesmaTaxa ?? r;
  };

  return (
    <FocusContext.Provider value={focusKey}>
      <section ref={ref} className="page formulario">
        <header className="page-header">
          <div>
            <h1>{t("sistema.tela.titulo")}</h1>
            <p>{t("sistema.tela.explicacao")}</p>
          </div>
        </header>

        {pendente && (
          <div className="confirmacao" role="alertdialog" aria-live="assertive">
            <p>{t("sistema.tela.confirmar", { count: pendente.restante })}</p>
            <div className="acoes">
              <ActionButton focusKey="tela-manter" label={t("sistema.tela.manter")} icon={<Check />} onSelect={() => void confirmar(true)} />
              <ActionButton estilo="secundaria" label={t("sistema.tela.reverter")} icon={<Undo2 />} onSelect={() => void confirmar(false)} />
            </div>
          </div>
        )}

        {monitores?.length === 0 && <p className="secao-texto">{t("sistema.tela.semMonitor")}</p>}

        {monitores && monitores.length > 1 && (
          <>
            <h2 className="secao-titulo">{t("sistema.tela.monitor")}</h2>
            <div className="acoes">
              {monitores.map((m, i) => (
                <ActionButton
                  key={m.id}
                  estilo="secundaria"
                  ativo={i === escolhido}
                  label={m.principal ? t("sistema.tela.principal", { nome: m.nome }) : m.nome}
                  icon={<IconeMonitor />}
                  onSelect={() => setEscolhido(i)}
                />
              ))}
            </div>
          </>
        )}

        {monitor && (
          <>
            <p className="secao-texto">
              {t("sistema.tela.atual", { nome: monitor.nome, largura: monitor.atual.largura, altura: monitor.atual.altura, hz: monitor.atual.hz })}
            </p>

            <h2 className="secao-titulo">{t("sistema.tela.resolucao")}</h2>
            <div className="acoes">
              {resolucoes.map((r) => {
                const atual = mesmaResolucao(r, monitor.atual);
                return (
                  <ActionButton
                    key={`${r.largura}x${r.altura}`}
                    focusKey={atual ? "tela-resolucao-atual" : undefined}
                    estilo="secundaria"
                    ativo={atual}
                    disabled={pendente !== null}
                    label={`${r.largura} × ${r.altura}`}
                    onSelect={() => void aplicar(modoPara(r))}
                  />
                );
              })}
            </div>

            <h2 className="secao-titulo">{t("sistema.tela.taxa")}</h2>
            <div className="acoes">
              {taxas.map((m) => (
                <ActionButton
                  key={m.hz}
                  estilo="secundaria"
                  ativo={m.hz === monitor.atual.hz}
                  disabled={pendente !== null}
                  label={t("sistema.tela.hz", { hz: m.hz })}
                  onSelect={() => void aplicar(m)}
                />
              ))}
            </div>

            {monitor.hdrSuportado && (
              <>
                <h2 className="secao-titulo">{t("sistema.tela.hdr")}</h2>
                <Toggle label={t("sistema.tela.hdrUsar")} ligado={monitor.hdrLigado} onChange={(v) => void mudarHdr(v)} />
              </>
            )}
          </>
        )}

        <h2 className="secao-titulo">{t("sistema.maisOpcoes")}</h2>
        <div className="acoes">
          <ActionButton
            estilo="secundaria"
            label={t("sistema.abrirNoWindows")}
            icon={<Settings2 />}
            onSelect={() => void abrirConfiguracaoWindows("tela").catch((e) => avisar(textoDoErro(e)))}
          />
        </div>
      </section>
    </FocusContext.Provider>
  );
}
