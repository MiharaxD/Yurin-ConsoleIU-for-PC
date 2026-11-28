import { useEffect, useState } from "react";
import { TopBar } from "./components/TopBar";
import { ButtonHints } from "./components/ButtonHints";
import { Backdrop } from "./components/Backdrop";
import { Home } from "./pages/Home";
import { Library } from "./pages/Library";
import { Settings } from "./pages/Settings";
import { GamePage } from "./pages/GamePage";
import { ArtPage } from "./pages/ArtPage";
import { ManualGamePage } from "./pages/ManualGamePage";
import { Apps } from "./pages/Apps";
import { Emuladores } from "./pages/Emuladores";
import { PerfilEmulador } from "./pages/PerfilEmulador";
import { EmuladorPage } from "./pages/EmuladorPage";
import { PlataformaPage } from "./pages/PlataformaPage";
import { Arquivos } from "./pages/Arquivos";
import { Web } from "./pages/Web";
import { SistemaAudio } from "./pages/sistema/SistemaAudio";
import { SistemaEnergia } from "./pages/sistema/SistemaEnergia";
import { SistemaRede } from "./pages/sistema/SistemaRede";
import { SistemaTela } from "./pages/sistema/SistemaTela";
import { TABS, type TabId } from "./navigation/tabs";
import { consumirVoltar, limparTelas, useTelaAtual, useTemInterceptador, voltarTela, type Tela } from "./navigation/telas";
import { onAction } from "./input/actions";
import { useBiblioteca } from "./library/store";
import { abrirMenuRapido } from "./library/api";
import { definirFundo } from "./library/fundo";
import { recusar, tocar } from "./feedback/sons";
import { PainelOpcoes } from "./components/PainelOpcoes";
import { abrirOpcoes, fecharOpcoes } from "./navigation/opcoes";

function TelaEmpilhada({ tela }: { tela: Tela }) {
  switch (tela.tipo) {
    case "jogo":
      return <GamePage key={tela.id} id={tela.id} />;
    case "arte":
      return <ArtPage key={tela.id} id={tela.id} />;
    case "jogoManual":
      return <ManualGamePage key={tela.id ?? "novo"} id={tela.id} app={tela.app} executavel={tela.executavel} />;
    case "emuladores":
      return <Emuladores />;
    case "perfilEmulador":
      return <PerfilEmulador />;
    case "emulador":
      return <EmuladorPage key={tela.id ?? tela.perfil ?? "novo"} id={tela.id} perfil={tela.perfil} />;
    case "plataforma":
      return <PlataformaPage key={tela.id} id={tela.id} />;
    case "pasta":
      return <Arquivos key={tela.caminho} caminho={tela.caminho} foco={tela.foco} />;
    case "sistema":
      switch (tela.secao) {
        case "audio":
          return <SistemaAudio />;
        case "rede":
          return <SistemaRede />;
        case "tela":
          return <SistemaTela />;
        case "energia":
          return <SistemaEnergia />;
      }
  }
}

function PaginaDaAba({ tab, onOpenTab }: { tab: TabId; onOpenTab: (tab: TabId) => void }) {
  switch (tab) {
    case "inicio":
      return <Home onOpenTab={onOpenTab} />;
    case "biblioteca":
      return <Library />;
    case "apps":
      return <Apps />;
    case "configuracoes":
      return <Settings />;
    case "web":
      return <Web />;
    case "arquivos":
      return <Arquivos />;
  }
}

export default function App() {
  const [tab, setTab] = useState<TabId>("inicio");
  const tela = useTelaAtual();
  const { aviso } = useBiblioteca();
  // B fecha um painel, volta uma tela ou leva ao Início; no Início sem nada aberto, não há dica de voltar.
  const painelAberto = useTemInterceptador();
  const voltar = painelAberto ? "dicas.fechar" : tela || tab !== "inicio" ? "dicas.voltar" : null;

  const abrirAba = (proxima: TabId) => {
    limparTelas();
    definirFundo(null);
    setTab(proxima);
  };

  // LB/RB (Q/E) circulam pelas abas; B (Esc) volta um nível: fecha a tela empilhada ou, na aba, vai ao Início.
  useEffect(
    () =>
      onAction((action) => {
        if (action === "tabPrev" || action === "tabNext") {
          fecharOpcoes();
          limparTelas();
          definirFundo(null);
          setTab((current) => {
            const index = TABS.findIndex((t) => t.id === current);
            const step = action === "tabNext" ? 1 : -1;
            return TABS[(index + step + TABS.length) % TABS.length].id;
          });
        } else if (action === "back") {
          tocar("voltar");
          if (!consumirVoltar() && !voltarTela()) setTab("inicio");
        } else if (action === "menu") {
          fecharOpcoes();
          void abrirMenuRapido();
        } else if (action === "opcoes") {
          if (abrirOpcoes()) tocar("confirmar");
          else recusar();
        }
      }),
    [],
  );

  return (
    <div className="shell">
      <Backdrop />
      <TopBar current={tab} onChange={abrirAba} />
      {tela ? <TelaEmpilhada tela={tela} /> : <PaginaDaAba tab={tab} onOpenTab={abrirAba} />}
      {aviso && (
        <div className="toast" role="status">
          {aviso}
        </div>
      )}
      <PainelOpcoes />
      <ButtonHints voltar={voltar} />
    </div>
  );
}
