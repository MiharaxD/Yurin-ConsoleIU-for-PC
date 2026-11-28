import { useEffect, useState, type ReactNode } from "react";
import { useTranslation } from "react-i18next";
import { invoke } from "@tauri-apps/api/core";
import {
  FocusContext,
  setFocus,
  useFocusable,
} from "@noriginmedia/norigin-spatial-navigation";
import {
  Clock,
  Download,
  ImageDown,
  Joystick,
  KeyRound,
  LayoutGrid,
  LogOut,
  Monitor,
  Power,
  Settings2,
  Trash2,
  User,
  Volume2,
  Wifi,
} from "lucide-react";
import { ActionButton } from "../components/ActionButton";
import { TextField } from "../components/TextField";
import { Toggle } from "../components/Toggle";
import {
  abrirConfiguracaoWindows,
  completarArtes,
  definirChaveSteamGridDb,
  steamGridDbConfigurado,
  type PaginaWindows,
} from "../library/api";
import { avisar, recarregar, textoDoErro, useBiblioteca } from "../library/store";
import { abrirTela, focarInicial, type SecaoSistema } from "../navigation/telas";
import { definirConfig, useConfig } from "../settings/config";
import { AcessibilidadeConfig } from "../settings/AcessibilidadeConfig";
import { BarraMenuConfig } from "../settings/BarraMenuConfig";
import { IgdbConfig } from "../settings/IgdbConfig";
import { ScreenScraperConfig } from "../settings/ScreenScraperConfig";
import { SteamContaConfig } from "../settings/SteamContaConfig";

const TELAS_SISTEMA: { secao: SecaoSistema; icone: ReactNode }[] = [
  { secao: "rede", icone: <Wifi /> },
  { secao: "audio", icone: <Volume2 /> },
  { secao: "tela", icone: <Monitor /> },
  { secao: "energia", icone: <Power /> },
];

/** O resto abre no Configurações do Windows, com o mouse virtual. */
const PAGINAS_WINDOWS: { pagina: PaginaWindows; icone: ReactNode }[] = [
  { pagina: "atualizacoes", icone: <Download /> },
  { pagina: "dataHora", icone: <Clock /> },
  { pagina: "contas", icone: <User /> },
  { pagina: "apps", icone: <LayoutGrid /> },
  { pagina: "inicio", icone: <Settings2 /> },
];

// Configurações do Yurin e do sistema (telas próprias para rede, áudio, tela e energia).
export function Settings() {
  const { t } = useTranslation();
  const config = useConfig();
  const { emuladores } = useBiblioteca();
  const { ref, focusKey } = useFocusable({
    focusKey: "configuracoes",
    saveLastFocusedChild: true,
  });
  const [configurado, setConfigurado] = useState(false);
  const [chave, setChave] = useState("");
  const [ocupado, setOcupado] = useState(false);

  // O foco começa numa opção, não no campo de texto: no campo, Q/E do teclado digitariam em vez de trocar de aba.
  useEffect(() => {
    focarInicial(() => setFocus("config-sons"));
    steamGridDbConfigurado().then(setConfigurado);
  }, []);

  const executar = async (acao: () => Promise<void>) => {
    if (ocupado) return;
    setOcupado(true);
    try {
      await acao();
    } catch (erro) {
      avisar(textoDoErro(erro));
    } finally {
      setOcupado(false);
    }
  };

  const salvarChave = () =>
    executar(async () => {
      if (!chave.trim()) return;
      avisar(t("config.validandoChave"));
      await definirChaveSteamGridDb(chave);
      setChave("");
      setConfigurado(true);
      avisar(t("config.chaveSalva"));
    });

  const apagarChave = () =>
    executar(async () => {
      await definirChaveSteamGridDb(null);
      setConfigurado(false);
      avisar(t("config.chaveRemovida"));
    });

  const buscarArteQueFalta = () =>
    executar(async () => {
      avisar(t("config.buscandoArte"));
      const baixadas = await completarArtes();
      await recarregar();
      avisar(t("config.artesBaixadas", { count: baixadas }));
    });

  return (
    <FocusContext.Provider value={focusKey}>
      <section ref={ref} className="page formulario">
        <header className="page-header">
          <h1>{t("abas.configuracoes")}</h1>
        </header>

        <h2 className="secao-titulo">{t("config.feedback")}</h2>
        <Toggle
          focusKey="config-sons"
          label={t("config.sons")}
          ligado={config.sons}
          onChange={(v) => definirConfig("sons", v)}
        />
        <Toggle
          label={t("config.vibracao")}
          ligado={config.vibracao}
          onChange={(v) => definirConfig("vibracao", v)}
        />

        <AcessibilidadeConfig />

        <BarraMenuConfig />

        <SteamContaConfig />

        <h2 className="secao-titulo">{t("config.arte")}</h2>
        <p className="secao-texto">
          {t(configurado ? "config.chaveConfigurada" : "config.semChave")}
        </p>
        <TextField
          tipo="password"
          label={t("config.chaveSteamGridDb")}
          dica={t("config.chaveDica")}
          value={chave}
          onChange={setChave}
          onEnter={salvarChave}
        />
        <div className="acoes">
          <ActionButton
            label={t("config.salvarChave")}
            icon={<KeyRound />}
            disabled={ocupado}
            onSelect={salvarChave}
          />
          {configurado && (
            <>
              <ActionButton
                estilo="secundaria"
                label={t("config.buscarArteQueFalta")}
                icon={<ImageDown />}
                disabled={ocupado}
                onSelect={buscarArteQueFalta}
              />
              <ActionButton
                estilo="secundaria"
                label={t("config.removerChave")}
                icon={<Trash2 />}
                disabled={ocupado}
                onSelect={apagarChave}
              />
            </>
          )}
        </div>

        <ScreenScraperConfig />

        <IgdbConfig />

        <h2 className="secao-titulo">{t("config.emuladores")}</h2>
        <p className="secao-texto">{t("config.emuladoresTexto", { count: emuladores.length })}</p>
        <div className="acoes">
          <ActionButton
            focusKey="config-emuladores"
            estilo="secundaria"
            label={t("inicio.gerenciarEmuladores")}
            icon={<Joystick />}
            onSelect={() => abrirTela({ tipo: "emuladores" })}
          />
        </div>

        <h2 className="secao-titulo">{t("config.sistema")}</h2>
        <div className="acoes">
          {TELAS_SISTEMA.map(({ secao, icone }) => (
            <ActionButton
              key={secao}
              focusKey={`config-sistema-${secao}`}
              estilo="secundaria"
              label={t(`sistema.${secao}.titulo`)}
              icon={icone}
              onSelect={() => abrirTela({ tipo: "sistema", secao })}
            />
          ))}
        </div>
        <h2 className="secao-titulo">{t("sistema.noWindows")}</h2>
        <p className="secao-texto">{t("sistema.noWindowsTexto")}</p>
        <div className="acoes">
          {PAGINAS_WINDOWS.map(({ pagina, icone }) => (
            <ActionButton
              key={pagina}
              estilo="secundaria"
              label={t(`sistema.paginas.${pagina}`)}
              icon={icone}
              onSelect={() => void abrirConfiguracaoWindows(pagina).catch((e) => avisar(textoDoErro(e)))}
            />
          ))}
        </div>
        <div className="acoes">
          <ActionButton
            estilo="secundaria"
            label={t("inicio.sair")}
            icon={<LogOut />}
            onSelect={() => invoke("sair_para_windows")}
          />
        </div>
      </section>
    </FocusContext.Provider>
  );
}
