import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { FocusContext, setFocus, useFocusable } from "@noriginmedia/norigin-spatial-navigation";
import { open } from "@tauri-apps/plugin-dialog";
import { FolderOpen, ImageOff } from "lucide-react";
import { ActionButton } from "../components/ActionButton";
import { FocusCard } from "../components/FocusCard";
import { Row } from "../components/Row";
import {
  buscarArtes,
  definirArteArquivo,
  definirArteUrl,
  removerArte,
  temNucleo,
  type OpcaoArte,
  type TipoArte,
} from "../library/api";
import { avisar, recarregar, textoDoErro, useBiblioteca } from "../library/store";

const TIPOS: TipoArte[] = ["capa", "banner", "logo", "icone"];

type Props = { id: string };

type Busca = { estado: "carregando" } | { estado: "pronto"; opcoes: OpcaoArte[] } | { estado: "erro"; mensagem: string };

// Escolha de arte: opções do SteamGridDB (e do ScreenScraper nas ROMs), imagem do computador ou remover a atual.
export function ArtPage({ id }: Props) {
  const { t } = useTranslation();
  const { jogos } = useBiblioteca();
  const jogo = jogos.find((j) => j.id === id);
  const { ref, focusKey } = useFocusable({ focusKey: "tela-arte", saveLastFocusedChild: true });
  const [tipo, setTipo] = useState<TipoArte>("capa");
  const [busca, setBusca] = useState<Busca>({ estado: "carregando" });
  const [aplicando, setAplicando] = useState(false);

  useEffect(() => {
    setFocus("arte-tipo-capa");
  }, []);

  useEffect(() => {
    let atual = true;
    setBusca({ estado: "carregando" });
    buscarArtes(id, tipo)
      .then((opcoes) => atual && setBusca({ estado: "pronto", opcoes }))
      .catch((erro) => atual && setBusca({ estado: "erro", mensagem: textoDoErro(erro) }));
    return () => {
      atual = false;
    };
  }, [id, tipo]);

  if (!jogo) return null;

  const aplicar = async (acao: () => Promise<unknown>) => {
    if (aplicando) return;
    setAplicando(true);
    try {
      await acao();
      await recarregar();
      avisar(t("arte.aplicada"));
    } catch (erro) {
      avisar(textoDoErro(erro));
    } finally {
      setAplicando(false);
    }
  };

  const escolherArquivo = async () => {
    if (!temNucleo) return;
    const caminho = await open({
      multiple: false,
      directory: false,
      filters: [{ name: t("arte.imagens"), extensions: ["png", "jpg", "jpeg", "webp"] }],
    });
    if (typeof caminho === "string") await aplicar(() => definirArteArquivo(id, tipo, caminho));
  };

  const temAtual = jogo[tipo] !== null;

  return (
    <FocusContext.Provider value={focusKey}>
      <section ref={ref} className="page">
        <header className="page-header">
          <div>
            <h1>{t("arte.titulo", { titulo: jogo.titulo })}</h1>
            <p>{t(`arte.dicas.${tipo}`)}</p>
          </div>
        </header>

        <Row layout="row">
          {TIPOS.map((t2) => (
            <ActionButton
              key={t2}
              focusKey={`arte-tipo-${t2}`}
              estilo="secundaria"
              ativo={t2 === tipo}
              label={t(`arte.tipos.${t2}`)}
              onSelect={() => setTipo(t2)}
            />
          ))}
        </Row>

        <Row layout="grid">
          <FocusCard
            variant={`opcao-arte ${tipo}`}
            label={t("arte.doComputador")}
            icon={<FolderOpen />}
            onSelect={escolherArquivo}
          />
          {temAtual && (
            <FocusCard
              variant={`opcao-arte ${tipo}`}
              label={t("arte.remover")}
              icon={<ImageOff />}
              onSelect={() => aplicar(() => removerArte(id, tipo))}
            />
          )}
          {busca.estado === "pronto" &&
            busca.opcoes.map((opcao, i) => (
              <FocusCard
                key={opcao.url}
                variant={`opcao-arte ${tipo} com-arte`}
                label={
                  opcao.largura > 0
                    ? t("arte.opcao", { n: i + 1, largura: opcao.largura, altura: opcao.altura })
                    : t("arte.opcaoSemTamanho", { n: i + 1, fonte: t(`arte.fontes.${opcao.fonte}`) })
                }
                onSelect={() => aplicar(() => definirArteUrl(id, tipo, opcao.url))}
              >
                <img src={opcao.miniatura} alt="" loading="lazy" />
              </FocusCard>
            ))}
        </Row>

        <p className="status" role="status">
          {aplicando
            ? t("arte.aplicando")
            : busca.estado === "carregando"
              ? t("arte.buscando")
              : busca.estado === "erro"
                ? busca.mensagem
                : busca.opcoes.length === 0
                  ? t("arte.nenhuma")
                  : null}
        </p>
      </section>
    </FocusContext.Provider>
  );
}
