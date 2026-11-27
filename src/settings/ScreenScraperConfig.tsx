import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { KeyRound, Trash2 } from "lucide-react";
import { ActionButton } from "../components/ActionButton";
import { TextField } from "../components/TextField";
import { definirCredenciaisScreenScraper, screenScraperConfigurado } from "../library/api";
import { avisar, textoDoErro } from "../library/store";

// Seção de Configurações com as credenciais do ScreenScraper (arte das ROMs). Os valores salvos nunca
// voltam para a interface: só se há credenciais ou não.
export function ScreenScraperConfig() {
  const { t } = useTranslation();
  const [configurado, setConfigurado] = useState(false);
  const [devid, setDevid] = useState("");
  const [devpassword, setDevpassword] = useState("");
  const [ssid, setSsid] = useState("");
  const [sspassword, setSspassword] = useState("");
  const [ocupado, setOcupado] = useState(false);

  useEffect(() => {
    void screenScraperConfigurado().then(setConfigurado);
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

  const salvar = () =>
    executar(async () => {
      if (!devid.trim() || !devpassword.trim()) {
        avisar(t("config.faltaDev"));
        return;
      }
      avisar(t("config.validandoCredenciais"));
      await definirCredenciaisScreenScraper({
        devid,
        devpassword,
        ssid: ssid.trim() || null,
        sspassword: sspassword.trim() || null,
      });
      setDevid("");
      setDevpassword("");
      setSsid("");
      setSspassword("");
      setConfigurado(true);
      avisar(t("config.credenciaisSalvas"));
    });

  const remover = () =>
    executar(async () => {
      await definirCredenciaisScreenScraper(null);
      setConfigurado(false);
      avisar(t("config.credenciaisRemovidas"));
    });

  return (
    <>
      <h2 className="secao-titulo">{t("config.screenscraper")}</h2>
      <p className="secao-texto">{t(configurado ? "config.screenscraperConfigurado" : "config.screenscraperSem")}</p>
      <TextField label={t("config.devid")} value={devid} onChange={setDevid} onEnter={salvar} />
      <TextField
        tipo="password"
        label={t("config.devpassword")}
        dica={t("config.credenciaisDica")}
        value={devpassword}
        onChange={setDevpassword}
        onEnter={salvar}
      />
      <TextField label={t("config.ssid")} value={ssid} onChange={setSsid} onEnter={salvar} />
      <TextField
        tipo="password"
        label={t("config.sspassword")}
        dica={t("config.credenciaisDica")}
        value={sspassword}
        onChange={setSspassword}
        onEnter={salvar}
      />
      <div className="acoes">
        <ActionButton label={t("config.salvarCredenciais")} icon={<KeyRound />} disabled={ocupado} onSelect={salvar} />
        {configurado && (
          <ActionButton
            estilo="secundaria"
            label={t("config.removerCredenciais")}
            icon={<Trash2 />}
            disabled={ocupado}
            onSelect={remover}
          />
        )}
      </div>
    </>
  );
}
