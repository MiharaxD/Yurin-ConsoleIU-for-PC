import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { FocusContext, setFocus, useFocusable } from "@noriginmedia/norigin-spatial-navigation";
import { Download, FileSearch, ImageIcon, MousePointer2, Pencil, Play, Star, Trash2 } from "lucide-react";
import { ActionButton } from "../components/ActionButton";
import { buscarMetadados, definirMouseVirtualDoExe, mouseVirtualDoExe, removerJogo, urlDaArte } from "../library/api";
import { definirFundo } from "../library/fundo";
import { formatarData, formatarLancamento, formatarTempo } from "../library/formato";
import {
  alternarFavorito,
  avisar,
  ehApp,
  ehLocal,
  iniciarJogo,
  instalarJogo,
  origem,
  podeInstalar,
  recarregar,
  textoDoErro,
  useBiblioteca,
} from "../library/store";
import { abrirTela, focarInicial, voltarTela } from "../navigation/telas";

type Props = { id: string };

// Tela do jogo: arte em destaque e ações (jogar, favoritar, mudar arte; editar e remover nos manuais).
export function GamePage({ id }: Props) {
  const { t } = useTranslation();
  const { jogos } = useBiblioteca();
  const jogo = jogos.find((j) => j.id === id);
  const { ref, focusKey } = useFocusable({ focusKey: "tela-jogo", saveLastFocusedChild: true });
  const [confirmandoRemocao, setConfirmandoRemocao] = useState(false);
  // Perfil de controle do app (mouse virtual ou nada); jogos abertos pelo Yurin já ficam no modo Jogo.
  const exeDoApp = jogo && ehApp(jogo) ? jogo.executavel : null;
  const [mouseVirtual, setMouseVirtual] = useState<boolean | null>(null);

  useEffect(() => {
    focarInicial(() => setFocus("jogo-principal"));
  }, []);

  useEffect(() => {
    if (jogo) definirFundo(jogo);
  }, [jogo]);

  useEffect(() => {
    if (!exeDoApp) return;
    let vivo = true;
    mouseVirtualDoExe(exeDoApp)
      .then((ligado) => vivo && setMouseVirtual(ligado))
      .catch((erro) => avisar(textoDoErro(erro)));
    return () => {
      vivo = false;
    };
  }, [exeDoApp]);

  if (!jogo) return null;

  const app = ehApp(jogo);
  const capa = urlDaArte(jogo.capa);
  const logo = urlDaArte(jogo.logo);

  const remover = async () => {
    if (!confirmandoRemocao) {
      setConfirmandoRemocao(true);
      return;
    }
    try {
      await removerJogo(jogo.id);
      voltarTela();
      await recarregar();
    } catch (erro) {
      avisar(textoDoErro(erro));
    }
  };

  const alternarMouseVirtual = async () => {
    if (!exeDoApp || mouseVirtual === null) return;
    try {
      await definirMouseVirtualDoExe(exeDoApp, !mouseVirtual);
      setMouseVirtual(!mouseVirtual);
    } catch (erro) {
      avisar(textoDoErro(erro));
    }
  };

  const buscarInformacoes = async () => {
    avisar(t("jogo.buscandoInformacoes", { titulo: jogo.titulo }));
    try {
      await buscarMetadados(jogo.id);
      await recarregar();
      avisar(t("jogo.informacoesAtualizadas"));
    } catch (erro) {
      avisar(textoDoErro(erro));
    }
  };

  // Metadados do IGDB: gêneros, lançamento e nota numa linha; desenvolvedora e publicadora noutra.
  const ficha = [
    jogo.generos.join(", ") || null,
    jogo.lancamento ? t("jogo.lancamento", { data: formatarLancamento(jogo.lancamento) }) : null,
    jogo.nota !== null ? t("jogo.nota", { nota: jogo.nota }) : null,
  ].filter(Boolean);
  const creditos = [
    jogo.desenvolvedora ? t("jogo.desenvolvedora", { nome: jogo.desenvolvedora }) : null,
    jogo.publicadora && jogo.publicadora !== jogo.desenvolvedora
      ? t("jogo.publicadora", { nome: jogo.publicadora })
      : null,
  ].filter(Boolean);

  const detalhes = [
    origem(jogo),
    jogo.tempoJogado > 0 ? t(app ? "jogo.tempoDeUso" : "jogo.tempoJogado", { tempo: formatarTempo(jogo.tempoJogado) }) : null,
    jogo.ultimaPartida ? t("jogo.ultimaVez", { data: formatarData(jogo.ultimaPartida) }) : null,
  ].filter(Boolean);

  return (
    <FocusContext.Provider value={focusKey}>
      <section ref={ref} className="page tela-jogo">
        <div className="tela-jogo-info">
          {logo ? <img className="tela-jogo-logo" src={logo} alt={jogo.titulo} /> : <h1>{jogo.titulo}</h1>}
          <p className="tela-jogo-detalhes">{detalhes.join(" · ")}</p>
          {ficha.length > 0 && <p className="tela-jogo-ficha">{ficha.join(" · ")}</p>}
          {jogo.descricao && <p className="tela-jogo-descricao">{jogo.descricao}</p>}
          {creditos.length > 0 && <p className="tela-jogo-creditos">{creditos.join(" · ")}</p>}
          <div className="acoes">
            {podeInstalar(jogo) ? (
              <ActionButton
                focusKey="jogo-principal"
                label={t("jogo.instalar")}
                icon={<Download />}
                onSelect={() => instalarJogo(jogo)}
              />
            ) : (
              <ActionButton
                focusKey="jogo-principal"
                label={t(!jogo.instalado ? "jogo.naoInstalado" : app ? "jogo.abrir" : "jogo.jogar")}
                icon={<Play />}
                disabled={!jogo.instalado}
                onSelect={() => iniciarJogo(jogo)}
              />
            )}
            <ActionButton
              focusKey="jogo-favorito"
              estilo="secundaria"
              label={t(jogo.favorito ? "jogo.desfavoritar" : "jogo.favoritar")}
              icon={<Star fill={jogo.favorito ? "currentColor" : "none"} />}
              onSelect={() => alternarFavorito(jogo)}
            />
            <ActionButton
              focusKey="jogo-arte"
              estilo="secundaria"
              label={t("jogo.mudarArte")}
              icon={<ImageIcon />}
              onSelect={() => abrirTela({ tipo: "arte", id: jogo.id })}
            />
            {exeDoApp && mouseVirtual !== null && (
              <ActionButton
                focusKey="jogo-mouse-virtual"
                estilo="secundaria"
                label={t(mouseVirtual ? "jogo.mouseVirtualLigado" : "jogo.mouseVirtualDesligado")}
                icon={<MousePointer2 />}
                ativo={mouseVirtual}
                onSelect={alternarMouseVirtual}
              />
            )}
            {!app && (
              <ActionButton
                focusKey="jogo-informacoes"
                estilo="secundaria"
                label={t("jogo.buscarInformacoes")}
                icon={<FileSearch />}
                onSelect={buscarInformacoes}
              />
            )}
            {ehLocal(jogo) && (
              <>
                <ActionButton
                  focusKey="jogo-editar"
                  estilo="secundaria"
                  label={t("jogo.editar")}
                  icon={<Pencil />}
                  onSelect={() => abrirTela({ tipo: "jogoManual", id: jogo.id, app })}
                />
                <ActionButton
                  estilo="secundaria"
                  label={t(confirmandoRemocao ? "jogo.confirmarRemocao" : "jogo.remover")}
                  icon={<Trash2 />}
                  onSelect={remover}
                />
              </>
            )}
          </div>
        </div>
        {capa && <img className="tela-jogo-capa" src={capa} alt="" />}
      </section>
    </FocusContext.Provider>
  );
}
