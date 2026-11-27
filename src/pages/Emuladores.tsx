import { useEffect } from "react";
import { useTranslation } from "react-i18next";
import { FocusContext, setFocus, useFocusable } from "@noriginmedia/norigin-spatial-navigation";
import { Plus } from "lucide-react";
import { ActionButton } from "../components/ActionButton";
import { EmuladorCard } from "../components/EmuladorCard";
import { Row } from "../components/Row";
import { useBiblioteca } from "../library/store";
import { abrirTela, focarInicial } from "../navigation/telas";

// Lista dos emuladores configurados (uma plataforma cada): escolher um abre o formulário de edição.
export function Emuladores() {
  const { t } = useTranslation();
  const { emuladores } = useBiblioteca();
  const { ref, focusKey } = useFocusable({ focusKey: "tela-emuladores", saveLastFocusedChild: true });

  useEffect(() => {
    focarInicial(() => setFocus("emuladores-adicionar"));
  }, []);

  return (
    <FocusContext.Provider value={focusKey}>
      <section ref={ref} className="page">
        <header className="page-header">
          <div>
            <h1>{t("emuladores.titulo")}</h1>
            <p>{t("emuladores.explicacao")}</p>
          </div>
          <div className="acoes">
            <ActionButton
              focusKey="emuladores-adicionar"
              estilo="secundaria"
              label={t("emuladores.adicionar")}
              icon={<Plus />}
              onSelect={() => abrirTela({ tipo: "perfilEmulador" })}
            />
          </div>
        </header>

        {emuladores.length > 0 ? (
          <Row layout="grid">
            {emuladores.map((emulador) => (
              <EmuladorCard
                key={emulador.id}
                grupo="emuladores"
                emulador={emulador}
                onSelect={() => abrirTela({ tipo: "emulador", id: emulador.id })}
              />
            ))}
          </Row>
        ) : (
          <div className="empty">
            <h2>{t("emuladores.vazioTitulo")}</h2>
            <p>{t("emuladores.vazioTexto")}</p>
          </div>
        )}
      </section>
    </FocusContext.Provider>
  );
}
