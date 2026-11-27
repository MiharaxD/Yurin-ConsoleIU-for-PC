import { useEffect } from "react";
import { useTranslation } from "react-i18next";
import { FocusContext, useFocusable } from "@noriginmedia/norigin-spatial-navigation";
import { Plus, RefreshCw } from "lucide-react";
import { ActionButton } from "../components/ActionButton";
import { GameCard } from "../components/GameCard";
import { Row } from "../components/Row";
import { abrirTela, focarInicial } from "../navigation/telas";
import { atualizarBiblioteca, ehApp, useBiblioteca } from "../library/store";

export function Library() {
  const { t } = useTranslation();
  const { jogos: todos, atualizando } = useBiblioteca();
  const jogos = todos.filter((j) => !ehApp(j));
  const { ref, focusKey, focusSelf } = useFocusable({ focusKey: "biblioteca", saveLastFocusedChild: true });

  // Instalados primeiro; dentro de cada grupo, a ordem alfabética que vem do banco.
  const ordenados = [...jogos].sort((a, b) => Number(b.instalado) - Number(a.instalado));
  const instalados = jogos.filter((j) => j.instalado).length;

  useEffect(() => {
    focarInicial(focusSelf);
  }, [focusSelf]);

  return (
    <FocusContext.Provider value={focusKey}>
      <section ref={ref} className="page">
        <header className="page-header">
          <div>
            <h1>{t("biblioteca.titulo")}</h1>
            <p>{t("biblioteca.total", { count: instalados })}</p>
          </div>
          <div className="acoes">
            <ActionButton
              focusKey="biblioteca-adicionar"
              estilo="secundaria"
              label={t("biblioteca.adicionar")}
              icon={<Plus />}
              onSelect={() => abrirTela({ tipo: "jogoManual" })}
            />
            <ActionButton
              estilo="secundaria"
              label={t(atualizando ? "biblioteca.atualizando" : "biblioteca.atualizar")}
              icon={<RefreshCw className={atualizando ? "spin" : undefined} />}
              disabled={atualizando}
              onSelect={atualizarBiblioteca}
            />
          </div>
        </header>

        {ordenados.length > 0 ? (
          <Row layout="grid">
            {ordenados.map((jogo) => (
              <GameCard key={jogo.id} grupo="biblioteca" jogo={jogo} formato="poster" />
            ))}
          </Row>
        ) : (
          <div className="empty">
            <h2>{t("biblioteca.vazioTitulo")}</h2>
            <p>{t("biblioteca.vazioTexto")}</p>
          </div>
        )}
      </section>
    </FocusContext.Provider>
  );
}
