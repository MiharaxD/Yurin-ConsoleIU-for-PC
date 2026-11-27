import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { FileSearch, KeyRound, Trash2 } from "lucide-react";
import { ActionButton } from "../components/ActionButton";
import { TextField } from "../components/TextField";
import { completarMetadados, definirCredenciaisIgdb, igdbConfigurado } from "../library/api";
import { avisar, recarregar, textoDoErro } from "../library/store";

// Seção de Configurações com o app da Twitch que dá acesso ao IGDB (descrição, gênero, data e nota dos
// jogos). Os valores salvos nunca voltam para a interface: só se há credenciais ou não.
export function IgdbConfig() {
  const { t } = useTranslation();
  const [configurado, setConfigurado] = useState(false);
  const [clientId, setClientId] = useState("");
  const [clientSecret, setClientSecret] = useState("");
  const [ocupado, setOcupado] = useState(false);

  useEffect(() => {
    void igdbConfigurado().then(setConfigurado);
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

  const buscarQueFalta = async () => {
    avisar(t("config.buscandoInformacoes"));
    const preenchidos = await completarMetadados();
    await recarregar();
    avisar(t("config.informacoesPreenchidas", { count: preenchidos }));
  };

  const salvar = () =>
    executar(async () => {
      if (!clientId.trim() || !clientSecret.trim()) {
        avisar(t("config.faltaIgdb"));
        return;
      }
      avisar(t("config.validandoCredenciais"));
      await definirCredenciaisIgdb({ clientId, clientSecret });
      setClientId("");
      setClientSecret("");
      setConfigurado(true);
      avisar(t("config.credenciaisSalvas"));
      await buscarQueFalta();
    });

  const remover = () =>
    executar(async () => {
      await definirCredenciaisIgdb(null);
      setConfigurado(false);
      avisar(t("config.credenciaisRemovidas"));
    });

  return (
    <>
      <h2 className="secao-titulo">{t("config.igdb")}</h2>
      <p className="secao-texto">{t(configurado ? "config.igdbConfigurado" : "config.igdbSem")}</p>
      <TextField label={t("config.igdbClientId")} value={clientId} onChange={setClientId} onEnter={salvar} />
      <TextField
        tipo="password"
        label={t("config.igdbClientSecret")}
        dica={t("config.credenciaisDica")}
        value={clientSecret}
        onChange={setClientSecret}
        onEnter={salvar}
      />
      <div className="acoes">
        <ActionButton label={t("config.salvarCredenciais")} icon={<KeyRound />} disabled={ocupado} onSelect={salvar} />
        {configurado && (
          <>
            <ActionButton
              estilo="secundaria"
              label={t("config.buscarInformacoesQueFaltam")}
              icon={<FileSearch />}
              disabled={ocupado}
              onSelect={() => executar(buscarQueFalta)}
            />
            <ActionButton
              estilo="secundaria"
              label={t("config.removerCredenciais")}
              icon={<Trash2 />}
              disabled={ocupado}
              onSelect={remover}
            />
          </>
        )}
      </div>
    </>
  );
}
