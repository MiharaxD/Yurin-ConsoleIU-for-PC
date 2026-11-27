import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { FocusContext, setFocus, useFocusable } from "@noriginmedia/norigin-spatial-navigation";
import { open } from "@tauri-apps/plugin-dialog";
import { FolderSearch, Globe, Plus, Search, Trash2 } from "lucide-react";
import { ActionButton } from "../components/ActionButton";
import { TextField } from "../components/TextField";
import { Toggle } from "../components/Toggle";
import {
  abrirBrave,
  caminhoBrave,
  definirBrave,
  gravarConfig,
  lerConfig,
  normalizarEndereco,
  temNucleo,
} from "../library/api";
import { avisar, textoDoErro } from "../library/store";
import { focarInicial } from "../navigation/telas";

type Site = { titulo: string; url: string };

const CHAVE_SITES = "web_sites";
const CHAVE_TELA_CHEIA = "web_tela_cheia";

function lerSites(valor: string | undefined): Site[] {
  try {
    const lista: unknown = JSON.parse(valor ?? "[]");
    return Array.isArray(lista)
      ? lista.filter((s): s is Site => typeof s?.titulo === "string" && typeof s?.url === "string")
      : [];
  } catch {
    return [];
  }
}

// Aba Web: abre o Brave (em tela cheia, com o mouse virtual) num endereço, numa busca ou num site salvo.
export function Web() {
  const { t } = useTranslation();
  const { ref, focusKey } = useFocusable({ focusKey: "web", saveLastFocusedChild: true });
  const [brave, setBrave] = useState<string | null | undefined>(undefined);
  const [endereco, setEndereco] = useState("");
  const [telaCheia, setTelaCheia] = useState(true);
  const [sites, setSites] = useState<Site[]>([]);
  const [novoTitulo, setNovoTitulo] = useState("");
  const [novoEndereco, setNovoEndereco] = useState("");

  useEffect(() => {
    void Promise.all([caminhoBrave(), lerConfig()]).then(([caminho, config]) => {
      setBrave(caminho);
      setTelaCheia(config[CHAVE_TELA_CHEIA] !== "0");
      setSites(lerSites(config[CHAVE_SITES]));
      focarInicial(() => setFocus(caminho ? "web-abrir-brave" : "web-escolher"));
    });
  }, []);

  const abrir = async (texto?: string) => {
    try {
      await abrirBrave(texto);
      avisar(t("web.abrindo"));
    } catch (erro) {
      avisar(textoDoErro(erro));
    }
  };

  const escolherBrave = async () => {
    if (!temNucleo) return;
    const caminho = await open({
      multiple: false,
      directory: false,
      filters: [{ name: t("manual.executaveis"), extensions: ["exe"] }],
    });
    if (typeof caminho !== "string") return;
    try {
      await definirBrave(caminho);
      setBrave(caminho);
    } catch (erro) {
      avisar(textoDoErro(erro));
    }
  };

  const gravarSites = (lista: Site[]) => {
    setSites(lista);
    void gravarConfig(CHAVE_SITES, JSON.stringify(lista));
  };

  const salvarSite = async () => {
    try {
      const url = await normalizarEndereco(novoEndereco);
      const titulo = novoTitulo.trim() || new URL(url).hostname;
      gravarSites([...sites, { titulo, url }]);
      setNovoTitulo("");
      setNovoEndereco("");
      avisar(t("web.siteSalvo", { titulo }));
    } catch (erro) {
      avisar(textoDoErro(erro));
    }
  };

  const removerSite = (indice: number) => {
    const titulo = sites[indice].titulo;
    gravarSites(sites.filter((_, i) => i !== indice));
    avisar(t("web.siteRemovido", { titulo }));
    setFocus(sites.length > 1 ? `web-site-${Math.max(0, indice - 1)}` : "web-abrir-brave");
  };

  return (
    <FocusContext.Provider value={focusKey}>
      <section ref={ref} className="page formulario">
        <header className="page-header">
          <h1>{t("abas.web")}</h1>
        </header>

        {brave === null ? (
          <p className="secao-texto">{t("web.semBrave")}</p>
        ) : (
          brave && <p className="secao-texto">{t("web.braveEm", { caminho: brave })}</p>
        )}
        <div className="acoes">
          <ActionButton
            focusKey="web-abrir-brave"
            label={t("web.abrirBrave")}
            icon={<Globe />}
            disabled={!brave}
            onSelect={() => void abrir()}
          />
          <ActionButton
            focusKey="web-escolher"
            estilo="secundaria"
            label={t("web.escolherBrave")}
            icon={<FolderSearch />}
            onSelect={() => void escolherBrave()}
          />
        </div>

        <TextField
          label={t("web.endereco")}
          dica={t("web.enderecoDica")}
          value={endereco}
          onChange={setEndereco}
          onEnter={() => void abrir(endereco)}
        />
        <div className="acoes">
          <ActionButton
            label={t("web.ir")}
            icon={<Search />}
            disabled={!brave || !endereco.trim()}
            onSelect={() => void abrir(endereco)}
          />
        </div>
        <Toggle
          label={t("web.telaCheia")}
          ligado={telaCheia}
          onChange={(ligado) => {
            setTelaCheia(ligado);
            void gravarConfig(CHAVE_TELA_CHEIA, ligado ? "1" : "0");
          }}
        />

        <h2 className="secao-titulo">{t("web.sites")}</h2>
        {sites.length === 0 && <p className="secao-texto">{t("web.semSites")}</p>}
        {sites.map((site, i) => (
          <div className="acoes" key={`${site.url}-${i}`}>
            <ActionButton
              focusKey={`web-site-${i}`}
              estilo="secundaria"
              label={site.titulo}
              icon={<Globe />}
              disabled={!brave}
              onSelect={() => void abrir(site.url)}
            />
            <ActionButton
              estilo="secundaria"
              label={t("web.remover")}
              icon={<Trash2 />}
              onSelect={() => removerSite(i)}
            />
          </div>
        ))}

        <h2 className="secao-titulo">{t("web.adicionar")}</h2>
        <TextField label={t("web.nomeSite")} value={novoTitulo} onChange={setNovoTitulo} />
        <TextField label={t("web.enderecoSite")} value={novoEndereco} onChange={setNovoEndereco} onEnter={() => void salvarSite()} />
        <div className="acoes">
          <ActionButton
            label={t("web.salvarSite")}
            icon={<Plus />}
            disabled={!novoEndereco.trim()}
            onSelect={() => void salvarSite()}
          />
        </div>
      </section>
    </FocusContext.Provider>
  );
}
