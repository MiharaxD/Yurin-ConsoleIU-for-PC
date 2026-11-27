import { useEffect, useRef, useState, type ReactNode } from "react";
import { useTranslation } from "react-i18next";
import { FocusContext, setFocus, useFocusable } from "@noriginmedia/norigin-spatial-navigation";
import { Check, Gauge, Moon, Power, RotateCcw, Settings2, X } from "lucide-react";
import { ActionButton } from "../../components/ActionButton";
import {
  abrirConfiguracaoWindows,
  acaoDeEnergia,
  definirPlanoDeEnergia,
  planosDeEnergia,
  type PlanoEnergia,
} from "../../library/api";
import { avisar, textoDoErro } from "../../library/store";
import { focarInicial } from "../../navigation/telas";

type Acao = "suspender" | "reiniciar" | "desligar";

const ACOES: { acao: Acao; icone: ReactNode }[] = [
  { acao: "suspender", icone: <Moon /> },
  { acao: "reiniciar", icone: <RotateCcw /> },
  { acao: "desligar", icone: <Power /> },
];

// Energia: plano de energia e suspender/reiniciar/desligar (sempre com confirmação).
export function SistemaEnergia() {
  const { t } = useTranslation();
  const { ref, focusKey } = useFocusable({ focusKey: "sistema-energia", saveLastFocusedChild: true });
  const [planos, setPlanos] = useState<PlanoEnergia[] | null>(null);
  const [confirmando, setConfirmando] = useState<Acao | null>(null);

  const carregar = () => planosDeEnergia().then(setPlanos, (erro) => avisar(textoDoErro(erro)));

  useEffect(() => {
    void carregar().then(() => focarInicial(() => setFocus("energia-suspender")));
  }, []);

  // Foco vai para a confirmação e volta ao botão ao cancelar (na primeira renderização vale o `focarInicial`).
  const ultima = useRef<Acao>("suspender");
  const montado = useRef(false);
  useEffect(() => {
    if (montado.current) setFocus(confirmando ? "energia-confirmar" : `energia-${ultima.current}`);
    montado.current = true;
  }, [confirmando]);

  const escolherPlano = async (plano: PlanoEnergia) => {
    try {
      await definirPlanoDeEnergia(plano.id);
      await carregar();
      avisar(t("sistema.energia.planoEscolhido", { nome: plano.nome }));
    } catch (erro) {
      avisar(textoDoErro(erro));
    }
  };

  const executar = async (acao: Acao) => {
    setConfirmando(null);
    try {
      await acaoDeEnergia(acao);
    } catch (erro) {
      avisar(textoDoErro(erro));
    }
  };

  return (
    <FocusContext.Provider value={focusKey}>
      <section ref={ref} className="page formulario">
        <header className="page-header">
          <div>
            <h1>{t("sistema.energia.titulo")}</h1>
            <p>{t("sistema.energia.explicacao")}</p>
          </div>
        </header>

        <div className="acoes">
          {ACOES.map(({ acao, icone }) => (
            <ActionButton
              key={acao}
              focusKey={`energia-${acao}`}
              estilo="secundaria"
              ativo={confirmando === acao}
              label={t(`sistema.energia.${acao}`)}
              icon={icone}
              onSelect={() => {
                ultima.current = acao;
                setConfirmando(acao);
              }}
            />
          ))}
        </div>
        {confirmando && (
          <div className="confirmacao" role="alertdialog">
            <p>{t(`sistema.energia.confirmar.${confirmando}`)}</p>
            <div className="acoes">
              <ActionButton
                focusKey="energia-confirmar"
                label={t(`sistema.energia.${confirmando}`)}
                icon={<Check />}
                onSelect={() => void executar(confirmando)}
              />
              <ActionButton estilo="secundaria" label={t("sistema.cancelar")} icon={<X />} onSelect={() => setConfirmando(null)} />
            </div>
          </div>
        )}

        <h2 className="secao-titulo">{t("sistema.energia.plano")}</h2>
        {planos?.length === 0 && <p className="secao-texto">{t("sistema.energia.semPlanos")}</p>}
        <div className="acoes">
          {planos?.map((plano) => (
            <ActionButton
              key={plano.id}
              estilo="secundaria"
              ativo={plano.ativo}
              label={plano.nome}
              icon={plano.ativo ? <Check /> : <Gauge />}
              onSelect={() => void escolherPlano(plano)}
            />
          ))}
        </div>

        <h2 className="secao-titulo">{t("sistema.maisOpcoes")}</h2>
        <div className="acoes">
          <ActionButton
            estilo="secundaria"
            label={t("sistema.abrirNoWindows")}
            icon={<Settings2 />}
            onSelect={() => void abrirConfiguracaoWindows("energia").catch((e) => avisar(textoDoErro(e)))}
          />
        </div>
      </section>
    </FocusContext.Provider>
  );
}
