import { useCallback, useEffect, useRef, useState, type ReactNode } from "react";
import { useTranslation } from "react-i18next";
import {
  doesFocusableExist,
  FocusContext,
  getCurrentFocusKey,
  setFocus,
  useFocusable,
} from "@noriginmedia/norigin-spatial-navigation";
import {
  AppWindow,
  Check,
  ClipboardPaste,
  Copy,
  Download,
  Eye,
  EyeOff,
  ExternalLink,
  File,
  FileArchive,
  FileAudio,
  FileImage,
  FileText,
  FileVideo,
  Folder,
  FolderOpen,
  FolderPlus,
  FolderUp,
  Gamepad2,
  HardDrive,
  Image,
  Monitor,
  Music,
  PackageOpen,
  Pencil,
  Scissors,
  Trash2,
  Video,
  X,
} from "lucide-react";
import { ActionButton } from "../components/ActionButton";
import { LinhaArquivo } from "../components/LinhaArquivo";
import { TextField } from "../components/TextField";
import { guardarNaArea, limparArea, useArea } from "../arquivos/area";
import { casaExtensoes, estaDentro, extensao, juntarCaminho, nomeDoCaminho, pastaAcima } from "../arquivos/caminhos";
import {
  abrirArquivo,
  colarItens,
  criarPasta,
  extrairArquivo,
  gravarConfig,
  importarLojas,
  lerConfig,
  listarPasta,
  locaisArquivos,
  paraLixeira,
  renomearItem,
  type Emulador,
  type ItemArquivo,
  type LocalArquivo,
} from "../library/api";
import { formatarBytes, formatarDataHora } from "../library/formato";
import { avisar, recarregar, textoDoErro, useBiblioteca } from "../library/store";
import { abrirTela, focarInicial, interceptarVoltar, limparTelas, substituirTela } from "../navigation/telas";

const LIMITE = 150;
const CHAVE_OCULTOS = "arquivos_ocultos";
const COMPACTADOS = ["zip", "7z"];
const EXECUTAVEIS = ["exe", "bat", "cmd"];

const chaveItem = (caminho: string) => `arq:${caminho}`;

const ICONES_LOCAL: Record<LocalArquivo["tipo"], ReactNode> = {
  areaDeTrabalho: <Monitor />,
  documentos: <FileText />,
  downloads: <Download />,
  imagens: <Image />,
  videos: <Video />,
  musicas: <Music />,
  disco: <HardDrive />,
};

const GRUPOS: [string[], ReactNode][] = [
  [["zip", "7z", "rar", "tar", "gz"], <FileArchive />],
  [["png", "jpg", "jpeg", "gif", "webp", "bmp"], <FileImage />],
  [["mp4", "mkv", "avi", "mov", "webm"], <FileVideo />],
  [["mp3", "flac", "wav", "ogg", "m4a"], <FileAudio />],
  [["txt", "md", "pdf", "doc", "docx", "log", "ini", "cfg"], <FileText />],
  [EXECUTAVEIS, <AppWindow />],
];

function iconeDoItem(item: ItemArquivo, ehRom: boolean): ReactNode {
  if (item.pasta) return <Folder />;
  if (ehRom) return <Gamepad2 />;
  const ext = extensao(item.nome);
  return GRUPOS.find(([extensoes]) => extensoes.includes(ext))?.[1] ?? <File />;
}

/** Tela da aba Arquivos: sem `caminho`, os locais (pastas do usuário, discos, pastas de ROMs); com, a pasta. */
export function Arquivos({ caminho, foco }: { caminho?: string; foco?: string }) {
  return caminho ? <Pasta caminho={caminho} foco={foco} /> : <Locais />;
}

function Locais() {
  const { t } = useTranslation();
  const { emuladores } = useBiblioteca();
  const area = useArea();
  const { ref, focusKey } = useFocusable({ focusKey: "arquivos", saveLastFocusedChild: true });
  const [locais, setLocais] = useState<LocalArquivo[] | null>(null);

  useEffect(() => {
    locaisArquivos().then(setLocais, (erro) => {
      setLocais([]);
      avisar(textoDoErro(erro));
    });
  }, []);

  useEffect(() => {
    if (locais?.[0]) focarInicial(() => setFocus(`local:${locais[0].caminho}`));
  }, [locais]);

  const abrir = (caminho: string) => abrirTela({ tipo: "pasta", caminho });
  const pastas = locais?.filter((l) => l.tipo !== "disco") ?? [];
  const discos = locais?.filter((l) => l.tipo === "disco") ?? [];
  const pastasDeRoms = emuladores.filter((e) => e.pastaRoms);

  const nomeDoDisco = (local: LocalArquivo) => {
    const letra = local.caminho.replace(/\\+$/, "");
    return local.nome ? t("arquivos.discoComNome", { nome: local.nome, letra }) : t("arquivos.disco", { letra });
  };

  return (
    <FocusContext.Provider value={focusKey}>
      <section ref={ref} className="page formulario">
        <header className="page-header">
          <div>
            <h1>{t("abas.arquivos")}</h1>
            <p>{t("arquivos.explicacao")}</p>
          </div>
        </header>
        {area && (
          <p className="secao-texto">{t(area.mover ? "arquivos.areaRecortado" : "arquivos.areaCopiado", { count: area.caminhos.length })}</p>
        )}
        {locais?.length === 0 && <p className="secao-texto">{t("arquivos.semLocais")}</p>}

        {pastas.length > 0 && <h2 className="secao-titulo">{t("arquivos.pastas")}</h2>}
        <div className="arquivos-lista">
          {pastas.map((local) => (
            <LinhaArquivo
              key={local.caminho}
              focusKey={`local:${local.caminho}`}
              icone={ICONES_LOCAL[local.tipo]}
              nome={t(`arquivos.tipos.${local.tipo}`)}
              detalhe={local.caminho}
              onSelect={() => abrir(local.caminho)}
            />
          ))}
        </div>

        {discos.length > 0 && <h2 className="secao-titulo">{t("arquivos.discos")}</h2>}
        <div className="arquivos-lista">
          {discos.map((local) => (
            <LinhaArquivo
              key={local.caminho}
              focusKey={`local:${local.caminho}`}
              icone={ICONES_LOCAL.disco}
              nome={nomeDoDisco(local)}
              detalhe={
                local.livre !== null && local.total !== null
                  ? t("arquivos.livreDe", { livre: formatarBytes(local.livre), total: formatarBytes(local.total) })
                  : undefined
              }
              onSelect={() => abrir(local.caminho)}
            />
          ))}
        </div>

        {pastasDeRoms.length > 0 && <h2 className="secao-titulo">{t("arquivos.pastasDeRoms")}</h2>}
        <div className="arquivos-lista">
          {pastasDeRoms.map((emulador) => (
            <LinhaArquivo
              key={emulador.id}
              focusKey={`local-rom:${emulador.id}`}
              icone={<Gamepad2 />}
              nome={emulador.plataforma}
              detalhe={emulador.pastaRoms}
              onSelect={() => abrir(emulador.pastaRoms)}
            />
          ))}
        </div>
      </section>
    </FocusContext.Provider>
  );
}

type Painel =
  | { modo: "acoes" | "renomear" | "lixeira" | "rom"; item: ItemArquivo }
  | { modo: "novaPasta" };

/** Painel flutuante: o foco fica preso nele até fechar (B fecha). */
function PainelArquivo({ titulo, texto, children }: { titulo: string; texto?: string; children: ReactNode }) {
  const { ref, focusKey } = useFocusable({ focusKey: "painel-arquivo", isFocusBoundary: true });
  return (
    <FocusContext.Provider value={focusKey}>
      <div ref={ref} className="confirmacao painel-arquivo" role="dialog" aria-label={titulo}>
        <h2>{titulo}</h2>
        {texto && <p>{texto}</p>}
        {children}
      </div>
    </FocusContext.Provider>
  );
}

function Pasta({ caminho, foco }: { caminho: string; foco?: string }) {
  const { t } = useTranslation();
  const { emuladores } = useBiblioteca();
  const area = useArea();
  const { ref, focusKey } = useFocusable({ focusKey: "pasta", saveLastFocusedChild: true });
  const [itens, setItens] = useState<ItemArquivo[] | null>(null);
  const [erroLeitura, setErroLeitura] = useState<string | null>(null);
  const [ocultos, setOcultos] = useState<boolean | null>(null);
  const [limite, setLimite] = useState(LIMITE);
  const [painel, setPainel] = useState<Painel | null>(null);
  const [nome, setNome] = useState("");
  const [ocupado, setOcupado] = useState(false);
  const focoDepois = useRef<string | null>(null);
  const focoAntesDoPainel = useRef<string | null>(null);
  const primeiraCarga = useRef(true);
  const acima = pastaAcima(caminho);

  useEffect(() => {
    lerConfig().then(
      (config) => setOcultos(config[CHAVE_OCULTOS] === "1"),
      () => setOcultos(false),
    );
  }, []);

  const carregar = useCallback(async () => {
    if (ocultos === null) return;
    try {
      setItens(await listarPasta(caminho, ocultos));
      setErroLeitura(null);
    } catch (erro) {
      setItens([]);
      setErroLeitura(textoDoErro(erro));
    }
  }, [caminho, ocultos]);

  useEffect(() => {
    void carregar();
  }, [carregar]);

  // Foco: na primeira carga, o item de onde se veio (voltar ou "Pasta acima"); depois de uma ação, o item afetado.
  useEffect(() => {
    if (!itens) return;
    const primeiro = itens[0] ? chaveItem(itens[0].caminho) : "arq-nova-pasta";
    if (primeiraCarga.current) {
      primeiraCarga.current = false;
      const alvo = foco ? chaveItem(foco) : null;
      focarInicial(() => setFocus(alvo && doesFocusableExist(alvo) ? alvo : primeiro));
      return;
    }
    const alvo = focoDepois.current;
    focoDepois.current = null;
    if (alvo && doesFocusableExist(alvo)) setFocus(alvo);
    else if (!doesFocusableExist(getCurrentFocusKey())) setFocus(primeiro);
  }, [itens, limite, foco]);

  // Painel aberto: B fecha o painel em vez de sair da pasta; o foco vai ao primeiro botão dele.
  const fecharPainel = useCallback(() => {
    setPainel(null);
    const volta = focoAntesDoPainel.current;
    if (volta && doesFocusableExist(volta)) setFocus(volta);
  }, []);
  useEffect(() => (painel ? interceptarVoltar(() => (fecharPainel(), true)) : undefined), [painel, fecharPainel]);
  useEffect(() => {
    if (painel) setFocus("painel-primeiro");
  }, [painel]);

  const abrirPainel = (proximo: Painel) => {
    if (!painel) focoAntesDoPainel.current = getCurrentFocusKey();
    if (proximo.modo === "renomear") setNome(proximo.item.nome);
    if (proximo.modo === "novaPasta") setNome("");
    setPainel(proximo);
  };

  /** Fecha o painel e roda a tarefa (uma por vez), avisando erro. */
  const executar = async (tarefa: () => Promise<void>, aviso?: string) => {
    if (ocupado) return;
    setPainel(null);
    setOcupado(true);
    if (aviso) avisar(aviso);
    try {
      await tarefa();
    } catch (erro) {
      avisar(textoDoErro(erro));
    } finally {
      setOcupado(false);
    }
  };

  const emuladoresDaRom = (item: ItemArquivo): Emulador[] =>
    item.pasta ? [] : emuladores.filter((e) => e.pastaRoms && casaExtensoes(item.nome, e.extensoes));

  const selecionar = (item: ItemArquivo) => {
    if (item.pasta) abrirTela({ tipo: "pasta", caminho: item.caminho }, chaveItem(item.caminho));
    else abrirPainel({ modo: "acoes", item });
  };

  const abrirNoWindows = (item: ItemArquivo) =>
    executar(async () => {
      await abrirArquivo(item.caminho);
      avisar(t("arquivos.abrindo", { nome: item.nome }));
    });

  const guardar = (item: ItemArquivo, mover: boolean) => {
    guardarNaArea([item.caminho], mover);
    fecharPainel();
    avisar(t(mover ? "arquivos.recortado" : "arquivos.copiado", { nome: item.nome }));
  };

  const colar = () => {
    if (!area) return;
    const { caminhos, mover } = area;
    return executar(
      async () => {
        await colarItens(caminhos, caminho, mover);
        if (mover) limparArea();
        focoDepois.current = chaveItem(juntarCaminho(caminho, nomeDoCaminho(caminhos[0])));
        await carregar();
        avisar(t("arquivos.colado"));
      },
      t(mover ? "arquivos.movendo" : "arquivos.copiando"),
    );
  };

  const renomear = (item: ItemArquivo) =>
    executar(async () => {
      const novo = await renomearItem(item.caminho, nome);
      focoDepois.current = chaveItem(novo);
      await carregar();
      avisar(t("arquivos.renomeado", { nome: nomeDoCaminho(novo) }));
    });

  const novaPasta = () =>
    executar(async () => {
      const nova = await criarPasta(caminho, nome);
      focoDepois.current = chaveItem(nova);
      await carregar();
      avisar(t("arquivos.pastaCriada", { nome: nomeDoCaminho(nova) }));
    });

  const mandarParaLixeira = (item: ItemArquivo) =>
    executar(async () => {
      const indice = itens?.findIndex((i) => i.caminho === item.caminho) ?? -1;
      const vizinho = itens?.[indice + 1] ?? itens?.[indice - 1];
      await paraLixeira([item.caminho]);
      focoDepois.current = vizinho ? chaveItem(vizinho.caminho) : null;
      await carregar();
      avisar(t("arquivos.naLixeira", { nome: item.nome }));
    });

  const extrair = (item: ItemArquivo) =>
    executar(async () => {
      const pasta = await extrairArquivo(item.caminho);
      focoDepois.current = chaveItem(pasta);
      await carregar();
      avisar(t("arquivos.extraido", { nome: nomeDoCaminho(pasta) }));
    }, t("arquivos.extraindo"));

  /** Copia a ROM para a pasta do emulador (se já não estiver nela) e varre as ROMs de novo. */
  const adicionarRom = (item: ItemArquivo, emulador: Emulador) =>
    executar(async () => {
      if (!estaDentro(item.caminho, emulador.pastaRoms)) {
        const existentes = await listarPasta(emulador.pastaRoms, true);
        if (existentes.some((e) => e.nome.toLowerCase() === item.nome.toLowerCase())) {
          avisar(t("arquivos.romJaExiste", { plataforma: emulador.plataforma }));
          return;
        }
        await colarItens([item.caminho], emulador.pastaRoms, false);
      }
      await importarLojas();
      await recarregar();
      avisar(t("arquivos.romAdicionada", { plataforma: emulador.plataforma }));
    }, t("arquivos.copiando"));

  const alternarOcultos = () => {
    const proximo = !ocultos;
    focoDepois.current = "arq-ocultos";
    setOcultos(proximo);
    void gravarConfig(CHAVE_OCULTOS, proximo ? "1" : "0");
  };

  const subir = () => {
    if (acima) substituirTela({ tipo: "pasta", caminho: acima, foco: caminho });
    else limparTelas();
  };

  const detalhe = (item: ItemArquivo) => {
    if (item.pasta) return t("arquivos.pasta");
    const tamanho = formatarBytes(item.tamanho);
    return item.modificado ? t("arquivos.detalhe", { tamanho, data: formatarDataHora(item.modificado) }) : tamanho;
  };

  const visiveis = itens?.slice(0, limite) ?? [];
  const restantes = (itens?.length ?? 0) - visiveis.length;

  const acoesDoItem = (item: ItemArquivo) => {
    const ext = extensao(item.nome);
    const roms = emuladoresDaRom(item);
    const botoes: { label: string; icon: ReactNode; onSelect: () => void }[] = [
      item.pasta
        ? { label: t("arquivos.abrirPasta"), icon: <FolderOpen />, onSelect: () => (setPainel(null), selecionar(item)) }
        : { label: t("arquivos.abrir"), icon: <ExternalLink />, onSelect: () => void abrirNoWindows(item) },
    ];
    if (!item.pasta && COMPACTADOS.includes(ext)) {
      botoes.push({ label: t("arquivos.extrair"), icon: <PackageOpen />, onSelect: () => void extrair(item) });
    }
    if (roms.length > 0) {
      botoes.push({
        label: t("arquivos.comoRom"),
        icon: <Gamepad2 />,
        onSelect: () => (roms.length === 1 ? void adicionarRom(item, roms[0]) : abrirPainel({ modo: "rom", item })),
      });
    }
    if (!item.pasta && EXECUTAVEIS.includes(ext)) {
      botoes.push(
        {
          label: t("arquivos.comoJogo"),
          icon: <Gamepad2 />,
          onSelect: () => (setPainel(null), abrirTela({ tipo: "jogoManual", executavel: item.caminho }, chaveItem(item.caminho))),
        },
        {
          label: t("arquivos.comoApp"),
          icon: <AppWindow />,
          onSelect: () => (setPainel(null), abrirTela({ tipo: "jogoManual", app: true, executavel: item.caminho }, chaveItem(item.caminho))),
        },
      );
    }
    botoes.push(
      { label: t("arquivos.copiar"), icon: <Copy />, onSelect: () => guardar(item, false) },
      { label: t("arquivos.recortar"), icon: <Scissors />, onSelect: () => guardar(item, true) },
      { label: t("arquivos.renomear"), icon: <Pencil />, onSelect: () => abrirPainel({ modo: "renomear", item }) },
      { label: t("arquivos.lixeira"), icon: <Trash2 />, onSelect: () => abrirPainel({ modo: "lixeira", item }) },
    );
    return botoes;
  };

  const cancelar = <ActionButton estilo="secundaria" label={t("arquivos.cancelar")} icon={<X />} onSelect={fecharPainel} />;

  return (
    <FocusContext.Provider value={focusKey}>
      <section ref={ref} className="page formulario">
        <header className="page-header">
          <div className="arquivos-titulo">
            <h1>{nomeDoCaminho(caminho)}</h1>
            <p>{caminho}</p>
          </div>
        </header>
        <div className="acoes">
          <ActionButton
            focusKey="arq-acima"
            estilo="secundaria"
            label={t(acima ? "arquivos.acima" : "arquivos.locais")}
            icon={<FolderUp />}
            onSelect={subir}
          />
          <ActionButton
            focusKey="arq-nova-pasta"
            estilo="secundaria"
            label={t("arquivos.novaPasta")}
            icon={<FolderPlus />}
            disabled={ocupado || erroLeitura !== null}
            onSelect={() => abrirPainel({ modo: "novaPasta" })}
          />
          {area && (
            <>
              <ActionButton
                focusKey="arq-colar"
                label={t("arquivos.colarAqui", { count: area.caminhos.length })}
                icon={<ClipboardPaste />}
                disabled={ocupado || erroLeitura !== null}
                onSelect={() => void colar()}
              />
              <ActionButton
                estilo="secundaria"
                label={t("arquivos.cancelarArea")}
                icon={<X />}
                onSelect={() => {
                  limparArea();
                  setFocus("arq-nova-pasta");
                }}
              />
            </>
          )}
          <ActionButton
            focusKey="arq-ocultos"
            estilo="secundaria"
            ativo={ocultos === true}
            label={t("arquivos.mostrarOcultos")}
            icon={ocultos ? <Eye /> : <EyeOff />}
            onSelect={alternarOcultos}
          />
        </div>

        {erroLeitura ? (
          <div className="empty">
            <h2>{t("arquivos.semAcesso")}</h2>
            <p>{erroLeitura}</p>
          </div>
        ) : (
          itens?.length === 0 && (
            <div className="empty">
              <h2>{t("arquivos.vazia")}</h2>
              <p>{t("arquivos.vaziaTexto")}</p>
            </div>
          )
        )}

        <div className="arquivos-lista">
          {visiveis.map((item) => (
            <LinhaArquivo
              key={item.caminho}
              focusKey={chaveItem(item.caminho)}
              icone={iconeDoItem(item, emuladoresDaRom(item).length > 0)}
              nome={item.nome}
              detalhe={detalhe(item)}
              apagado={item.oculto || (area?.mover === true && area.caminhos.includes(item.caminho))}
              onSelect={() => selecionar(item)}
              onOpcoes={() => abrirPainel({ modo: "acoes", item })}
              rotuloOpcoes={t("arquivos.opcoes", { nome: item.nome })}
            />
          ))}
        </div>
        {restantes > 0 && (
          <div className="acoes arquivos-mais">
            <ActionButton
              estilo="secundaria"
              label={t("arquivos.mostrarMais", { count: restantes })}
              onSelect={() => {
                focoDepois.current = chaveItem(itens![limite].caminho);
                setLimite((l) => l + LIMITE);
              }}
            />
          </div>
        )}

        {painel?.modo === "acoes" && (
          <PainelArquivo titulo={painel.item.nome}>
            <div className="acoes">
              {acoesDoItem(painel.item).map((botao, i) => (
                <ActionButton
                  key={botao.label}
                  focusKey={i === 0 ? "painel-primeiro" : undefined}
                  estilo={i === 0 ? "primaria" : "secundaria"}
                  disabled={ocupado}
                  {...botao}
                />
              ))}
            </div>
          </PainelArquivo>
        )}
        {(painel?.modo === "renomear" || painel?.modo === "novaPasta") && (
          <PainelArquivo titulo={t(painel.modo === "renomear" ? "arquivos.renomear" : "arquivos.novaPasta")}>
            <TextField
              label={t("arquivos.nome")}
              value={nome}
              onChange={setNome}
              onEnter={() => void (painel.modo === "renomear" ? renomear(painel.item) : novaPasta())}
            />
            <div className="acoes">
              <ActionButton
                focusKey="painel-primeiro"
                label={t(painel.modo === "renomear" ? "arquivos.salvar" : "arquivos.criar")}
                icon={<Check />}
                disabled={!nome.trim() || ocupado}
                onSelect={() => void (painel.modo === "renomear" ? renomear(painel.item) : novaPasta())}
              />
              {cancelar}
            </div>
          </PainelArquivo>
        )}
        {painel?.modo === "lixeira" && (
          <PainelArquivo titulo={t("arquivos.lixeira")} texto={t("arquivos.confirmarLixeira", { nome: painel.item.nome })}>
            <div className="acoes">
              <ActionButton
                focusKey="painel-primeiro"
                label={t("arquivos.lixeira")}
                icon={<Trash2 />}
                disabled={ocupado}
                onSelect={() => void mandarParaLixeira(painel.item)}
              />
              {cancelar}
            </div>
          </PainelArquivo>
        )}
        {painel?.modo === "rom" && (
          <PainelArquivo titulo={t("arquivos.comoRom")} texto={t("arquivos.escolherPlataforma", { nome: painel.item.nome })}>
            <div className="acoes">
              {emuladoresDaRom(painel.item).map((emulador, i) => (
                <ActionButton
                  key={emulador.id}
                  focusKey={i === 0 ? "painel-primeiro" : undefined}
                  estilo="secundaria"
                  label={emulador.plataforma}
                  icon={<Gamepad2 />}
                  disabled={ocupado}
                  onSelect={() => void adicionarRom(painel.item, emulador)}
                />
              ))}
              {cancelar}
            </div>
          </PainelArquivo>
        )}
      </section>
    </FocusContext.Provider>
  );
}
