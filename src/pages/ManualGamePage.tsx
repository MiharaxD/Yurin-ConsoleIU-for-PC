import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { FocusContext, setFocus, useFocusable } from "@noriginmedia/norigin-spatial-navigation";
import { open } from "@tauri-apps/plugin-dialog";
import { Check, FolderOpen } from "lucide-react";
import { ActionButton } from "../components/ActionButton";
import { TextField } from "../components/TextField";
import { adicionarJogoManual, editarJogoManual, temNucleo } from "../library/api";
import { avisar, jogoPorId, recarregar, textoDoErro } from "../library/store";
import { substituirTela, voltarTela } from "../navigation/telas";

type Props = { id?: string; app?: boolean; executavel?: string };

/** Nome sugerido a partir do executável: "C:\Jogos\Hollow Knight\hollow_knight.exe" → "Hollow Knight". */
function nomeSugerido(caminho: string): string {
  const partes = caminho.split(/[\\/]/);
  return partes.at(-2) ?? partes.at(-1)?.replace(/\.[^.]+$/, "") ?? "";
}

// Adicionar ou editar um jogo manual ou um app: nome, executável e argumentos.
export function ManualGamePage({ id, app: novoApp = false, executavel: sugerido }: Props) {
  const { t } = useTranslation();
  const existente = id ? jogoPorId(id) : undefined;
  const app = existente ? existente.loja === "app" : novoApp;
  // Textos próprios de app em "manual.app.*"; os comuns ficam em "manual.*".
  const texto = (chave: string) => t(app ? `manual.app.${chave}` : `manual.${chave}`);
  const { ref, focusKey } = useFocusable({ focusKey: "tela-jogo-manual", saveLastFocusedChild: true });
  const [titulo, setTitulo] = useState(existente?.titulo ?? (sugerido ? nomeSugerido(sugerido) : ""));
  const [executavel, setExecutavel] = useState(existente?.executavel ?? sugerido ?? "");
  const [argumentos, setArgumentos] = useState(existente?.argumentos ?? "");
  const [salvando, setSalvando] = useState(false);

  // O foco começa no botão, nunca num campo de texto (Q/E digitariam em vez de trocar de aba).
  useEffect(() => {
    setFocus("manual-executavel");
  }, []);

  const escolherExecutavel = async () => {
    if (!temNucleo) return;
    const caminho = await open({
      multiple: false,
      directory: false,
      filters: [{ name: t("manual.executaveis"), extensions: ["exe", "bat", "cmd"] }],
    });
    if (typeof caminho !== "string") return;
    setExecutavel(caminho);
    if (!titulo.trim()) setTitulo(nomeSugerido(caminho));
  };

  const salvar = async () => {
    if (salvando) return;
    if (!titulo.trim() || !executavel.trim()) {
      avisar(texto("faltaCampo"));
      return;
    }
    setSalvando(true);
    const dados = { titulo, executavel, argumentos: argumentos.trim() || null };
    try {
      if (id) {
        await editarJogoManual(id, dados);
        await recarregar();
        voltarTela();
      } else {
        const novo = await adicionarJogoManual(dados, app);
        await recarregar();
        substituirTela({ tipo: "jogo", id: novo });
      }
      avisar(texto("salvo"));
    } catch (erro) {
      avisar(textoDoErro(erro));
    } finally {
      setSalvando(false);
    }
  };

  return (
    <FocusContext.Provider value={focusKey}>
      <section ref={ref} className="page formulario">
        <header className="page-header">
          <div>
            <h1>{texto(id ? "tituloEditar" : "tituloNovo")}</h1>
            <p>{texto("explicacao")}</p>
          </div>
        </header>

        <div className="campo-com-botao">
          <div className="field leitura">
            <span className="field-label">{t("manual.executavel")}</span>
            <span className="field-valor">{executavel || t("manual.nenhumArquivo")}</span>
          </div>
          <ActionButton
            focusKey="manual-executavel"
            estilo="secundaria"
            label={t("manual.escolherArquivo")}
            icon={<FolderOpen />}
            onSelect={escolherExecutavel}
          />
        </div>
        <TextField label={t("manual.nome")} value={titulo} onChange={setTitulo} onEnter={salvar} />
        <TextField
          label={t("manual.argumentos")}
          dica={t("manual.argumentosDica")}
          value={argumentos}
          onChange={setArgumentos}
          onEnter={salvar}
        />
        <div className="acoes">
          <ActionButton label={t("manual.salvar")} icon={<Check />} disabled={salvando} onSelect={salvar} />
        </div>
      </section>
    </FocusContext.Provider>
  );
}
