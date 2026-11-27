import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { FocusContext, setFocus, useFocusable } from "@noriginmedia/norigin-spatial-navigation";
import { open } from "@tauri-apps/plugin-dialog";
import { Check, FolderOpen, Trash2 } from "lucide-react";
import { ActionButton } from "../components/ActionButton";
import { TextField } from "../components/TextField";
import {
  PERFIL_PERSONALIZADO,
  adicionarEmulador,
  editarEmulador,
  perfisEmulador,
  removerEmulador,
  temNucleo,
  type PerfilEmulador,
} from "../library/api";
import { avisar, emuladorPorId, recarregar, textoDoErro, useBiblioteca } from "../library/store";
import { substituirTela, voltarTela } from "../navigation/telas";

type Props = { id?: number; perfil?: string };

// Cadastrar ou editar um emulador: executável, pasta das ROMs, plataforma, argumentos com {rom} e extensões.
export function EmuladorPage({ id, perfil: perfilNovo = PERFIL_PERSONALIZADO }: Props) {
  const { t } = useTranslation();
  const { emuladores } = useBiblioteca();
  const existente = id !== undefined ? emuladores.find((e) => e.id === id) : undefined;
  const perfilId = existente?.perfil ?? perfilNovo;
  const { ref, focusKey } = useFocusable({ focusKey: "tela-emulador", saveLastFocusedChild: true });
  const [perfil, setPerfil] = useState<PerfilEmulador>();
  const [executavel, setExecutavel] = useState(existente?.executavel ?? "");
  const [pastaRoms, setPastaRoms] = useState(existente?.pastaRoms ?? "");
  const [plataforma, setPlataforma] = useState(existente?.plataforma ?? "");
  const [argumentos, setArgumentos] = useState(existente?.argumentos ?? "{rom}");
  const [extensoes, setExtensoes] = useState(existente?.extensoes ?? "");
  const [salvando, setSalvando] = useState(false);
  const [confirmandoRemocao, setConfirmandoRemocao] = useState(false);

  // O foco começa no botão, nunca num campo de texto (Q/E digitariam em vez de trocar de aba).
  useEffect(() => {
    setFocus("emulador-executavel");
  }, []);

  // Perfil pronto: no cadastro, preenche plataforma, argumentos e extensões sugeridos.
  useEffect(() => {
    if (perfilId === PERFIL_PERSONALIZADO) return;
    void perfisEmulador().then((perfis) => {
      const achado = perfis.find((p) => p.id === perfilId);
      setPerfil(achado);
      if (achado && !existente) {
        setPlataforma(achado.plataforma);
        setArgumentos(achado.argumentos);
        setExtensoes(achado.extensoes);
      }
    });
    // Só depende do perfil: `existente` muda a cada recarga da biblioteca e não deve repreencher o formulário.
  }, [perfilId]);

  const escolherExecutavel = async () => {
    if (!temNucleo) return;
    const caminho = await open({
      multiple: false,
      directory: false,
      filters: [{ name: t("manual.executaveis"), extensions: ["exe", "bat", "cmd"] }],
    });
    if (typeof caminho === "string") setExecutavel(caminho);
  };

  const escolherPasta = async () => {
    if (!temNucleo) return;
    const caminho = await open({ multiple: false, directory: true });
    if (typeof caminho === "string") setPastaRoms(caminho);
  };

  const salvar = async () => {
    if (salvando) return;
    if (!executavel.trim() || !pastaRoms.trim() || !plataforma.trim()) {
      avisar(t("emuladores.faltaCampo"));
      return;
    }
    setSalvando(true);
    avisar(t("emuladores.salvando"));
    const dados = { perfil: perfilId, plataforma, executavel, argumentos, pastaRoms, extensoes };
    try {
      const salvo = id !== undefined ? (await editarEmulador(id, dados), id) : await adicionarEmulador(dados);
      await recarregar();
      const roms = emuladorPorId(salvo)?.roms ?? 0;
      avisar(t("emuladores.salvo", { count: roms }));
      if (id !== undefined) voltarTela();
      else substituirTela({ tipo: "plataforma", id: salvo });
    } catch (erro) {
      avisar(textoDoErro(erro));
    } finally {
      setSalvando(false);
    }
  };

  const remover = async () => {
    if (id === undefined) return;
    if (!confirmandoRemocao) {
      setConfirmandoRemocao(true);
      return;
    }
    try {
      await removerEmulador(id);
      await recarregar();
      voltarTela();
      avisar(t("emuladores.removido"));
    } catch (erro) {
      avisar(textoDoErro(erro));
    }
  };

  const explicacao = perfil
    ? t("emuladores.explicacaoPerfil", { emulador: perfil.emulador, executavel: perfil.executavel })
    : t("emuladores.explicacaoPersonalizado");

  return (
    <FocusContext.Provider value={focusKey}>
      <section ref={ref} className="page formulario">
        <header className="page-header">
          <div>
            <h1>{t(id !== undefined ? "emuladores.tituloEditar" : "emuladores.tituloNovo")}</h1>
            <p>{explicacao}</p>
          </div>
        </header>

        <div className="campo-com-botao">
          <div className="field leitura">
            <span className="field-label">{t("emuladores.executavel")}</span>
            <span className="field-valor">{executavel || t("manual.nenhumArquivo")}</span>
          </div>
          <ActionButton
            focusKey="emulador-executavel"
            estilo="secundaria"
            label={t("manual.escolherArquivo")}
            icon={<FolderOpen />}
            onSelect={escolherExecutavel}
          />
        </div>
        <div className="campo-com-botao">
          <div className="field leitura">
            <span className="field-label">{t("emuladores.pastaRoms")}</span>
            <span className="field-valor">{pastaRoms || t("emuladores.nenhumaPasta")}</span>
          </div>
          <ActionButton
            estilo="secundaria"
            label={t("emuladores.escolherPasta")}
            icon={<FolderOpen />}
            onSelect={escolherPasta}
          />
        </div>
        <TextField label={t("emuladores.plataforma")} value={plataforma} onChange={setPlataforma} onEnter={salvar} />
        <TextField
          label={t("emuladores.argumentos")}
          dica={t("emuladores.argumentosDica")}
          value={argumentos}
          onChange={setArgumentos}
          onEnter={salvar}
        />
        <TextField
          label={t("emuladores.extensoes")}
          dica={t("emuladores.extensoesDica")}
          value={extensoes}
          onChange={setExtensoes}
          onEnter={salvar}
        />
        <div className="acoes">
          <ActionButton
            label={t(salvando ? "emuladores.salvando" : "emuladores.salvar")}
            icon={<Check />}
            disabled={salvando}
            onSelect={salvar}
          />
          {id !== undefined && (
            <ActionButton
              estilo="secundaria"
              label={t(confirmandoRemocao ? "emuladores.confirmarRemocao" : "emuladores.remover")}
              icon={<Trash2 />}
              onSelect={remover}
            />
          )}
        </div>
      </section>
    </FocusContext.Provider>
  );
}
