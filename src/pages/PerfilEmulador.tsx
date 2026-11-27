import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { FocusContext, setFocus, useFocusable } from "@noriginmedia/norigin-spatial-navigation";
import { Joystick, Wrench } from "lucide-react";
import { FocusCard } from "../components/FocusCard";
import { Row } from "../components/Row";
import { PERFIL_PERSONALIZADO, perfisEmulador, type PerfilEmulador as Perfil } from "../library/api";
import { substituirTela } from "../navigation/telas";

// Primeiro passo de "Adicionar emulador": escolher um perfil pronto (ou personalizado) que preenche o formulário.
export function PerfilEmulador() {
  const { t } = useTranslation();
  const { ref, focusKey } = useFocusable({ focusKey: "tela-perfil-emulador", saveLastFocusedChild: true });
  const [perfis, setPerfis] = useState<Perfil[]>([]);

  useEffect(() => {
    void perfisEmulador().then(setPerfis);
  }, []);

  // Foco no primeiro perfil quando a lista chega (o personalizado, sempre presente, fica no fim).
  useEffect(() => {
    setFocus(perfis.length > 0 ? `perfil:${perfis[0].id}` : `perfil:${PERFIL_PERSONALIZADO}`);
  }, [perfis]);

  const escolher = (perfil: string) => substituirTela({ tipo: "emulador", perfil });

  return (
    <FocusContext.Provider value={focusKey}>
      <section ref={ref} className="page">
        <header className="page-header">
          <div>
            <h1>{t("emuladores.perfilTitulo")}</h1>
            <p>{t("emuladores.perfilExplicacao")}</p>
          </div>
        </header>

        <Row layout="grid">
          {perfis.map((perfil) => (
            <FocusCard
              key={perfil.id}
              focusKey={`perfil:${perfil.id}`}
              label={`${perfil.plataforma} · ${perfil.emulador}`}
              onSelect={() => escolher(perfil.id)}
            >
              <Joystick />
              <span className="card-titulo">{perfil.plataforma}</span>
              <span className="card-sub">{perfil.emulador}</span>
            </FocusCard>
          ))}
          <FocusCard
            focusKey={`perfil:${PERFIL_PERSONALIZADO}`}
            label={t("emuladores.personalizado")}
            onSelect={() => escolher(PERFIL_PERSONALIZADO)}
          >
            <Wrench />
            <span className="card-titulo">{t("emuladores.personalizado")}</span>
            <span className="card-sub">{t("emuladores.personalizadoTexto")}</span>
          </FocusCard>
        </Row>
      </section>
    </FocusContext.Provider>
  );
}
