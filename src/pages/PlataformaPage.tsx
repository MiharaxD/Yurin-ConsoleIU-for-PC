import { useEffect } from "react";
import { useTranslation } from "react-i18next";
import { FocusContext, setFocus, useFocusable } from "@noriginmedia/norigin-spatial-navigation";
import { Pencil } from "lucide-react";
import { ActionButton } from "../components/ActionButton";
import { GameCard } from "../components/GameCard";
import { Row } from "../components/Row";
import { definirFundo } from "../library/fundo";
import { useBiblioteca } from "../library/store";
import { abrirTela, focarInicial, voltarTela } from "../navigation/telas";

type Props = { id: number };

// Jogos de uma plataforma (as ROMs de um emulador), com atalho para editar o emulador.
export function PlataformaPage({ id }: Props) {
  const { t } = useTranslation();
  const { jogos, emuladores } = useBiblioteca();
  const emulador = emuladores.find((e) => e.id === id);
  // Instalados (achados na última varredura) primeiro; dentro de cada grupo, a ordem alfabética do banco.
  const roms = jogos.filter((j) => j.emulador === id).sort((a, b) => Number(b.instalado) - Number(a.instalado));
  const { ref, focusKey } = useFocusable({ focusKey: "tela-plataforma", saveLastFocusedChild: true });
  const temRoms = roms.length > 0;

  useEffect(() => {
    definirFundo(null);
  }, []);

  useEffect(() => {
    focarInicial(() => setFocus(temRoms ? `plataforma:${roms[0].id}` : "plataforma-editar"));
    // Foco inicial só na montagem e quando a lista deixa de estar vazia.
  }, [temRoms]);

  // Emulador removido (pela tela de edição empilhada sobre esta): não há o que mostrar.
  useEffect(() => {
    if (!emulador) voltarTela();
  }, [emulador]);

  if (!emulador) return null;

  return (
    <FocusContext.Provider value={focusKey}>
      <section ref={ref} className="page">
        <header className="page-header">
          <div>
            <h1>{emulador.plataforma}</h1>
            <p>{t("emuladores.roms", { count: emulador.roms })}</p>
          </div>
          <div className="acoes">
            <ActionButton
              focusKey="plataforma-editar"
              estilo="secundaria"
              label={t("emuladores.editar")}
              icon={<Pencil />}
              onSelect={() => abrirTela({ tipo: "emulador", id })}
            />
          </div>
        </header>

        {temRoms ? (
          <Row layout="grid">
            {roms.map((jogo) => (
              <GameCard key={jogo.id} grupo="plataforma" jogo={jogo} formato="poster" />
            ))}
          </Row>
        ) : (
          <div className="empty">
            <h2>{t("emuladores.plataformaVaziaTitulo")}</h2>
            <p>{t("emuladores.plataformaVaziaTexto")}</p>
          </div>
        )}
      </section>
    </FocusContext.Provider>
  );
}
