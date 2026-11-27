import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { KeyRound, Trash2 } from "lucide-react";
import { ActionButton } from "../components/ActionButton";
import { TextField } from "../components/TextField";
import { definirChaveSteam, steamConfigurado } from "../library/api";
import { atualizarBiblioteca, avisar, textoDoErro } from "../library/store";

// Seção de Configurações com a chave da Web API da Steam, que traz os jogos da conta (inclusive os não
// instalados). A chave salva nunca volta para a interface.
export function SteamContaConfig() {
  const { t } = useTranslation();
  const [configurado, setConfigurado] = useState(false);
  const [chave, setChave] = useState("");
  const [ocupado, setOcupado] = useState(false);

  useEffect(() => {
    void steamConfigurado().then(setConfigurado);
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
      if (!chave.trim()) return;
      avisar(t("config.validandoChaveSteam"));
      await definirChaveSteam(chave);
      setChave("");
      setConfigurado(true);
      avisar(t("config.chaveSteamSalva"));
      void atualizarBiblioteca();
    });

  const remover = () =>
    executar(async () => {
      await definirChaveSteam(null);
      setConfigurado(false);
      avisar(t("config.chaveSteamRemovida"));
    });

  return (
    <>
      <h2 className="secao-titulo">{t("config.contas")}</h2>
      <p className="secao-texto">{t(configurado ? "config.steamConfigurada" : "config.steamSem")}</p>
      <TextField
        tipo="password"
        label={t("config.chaveSteam")}
        dica={t("config.chaveSteamDica")}
        value={chave}
        onChange={setChave}
        onEnter={salvar}
      />
      <div className="acoes">
        <ActionButton label={t("config.salvarChave")} icon={<KeyRound />} disabled={ocupado} onSelect={salvar} />
        {configurado && (
          <ActionButton
            estilo="secundaria"
            label={t("config.removerChave")}
            icon={<Trash2 />}
            disabled={ocupado}
            onSelect={remover}
          />
        )}
      </div>
    </>
  );
}
