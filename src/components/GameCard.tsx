import { useTranslation } from "react-i18next";
import { FocusCard } from "./FocusCard";
import { urlDaArte, type Jogo } from "../library/api";
import { definirFundo } from "../library/fundo";
import { abrirTela } from "../navigation/telas";
import { origem } from "../library/store";
import { opcoesDoJogo } from "./opcoesDoJogo";

type Props = {
  jogo: Jogo;
  /** `poster` (2:3, grade da Biblioteca) ou `wide` (16:9, fileiras do Início). */
  formato: "poster" | "wide";
  /** Prefixo do focusKey (o mesmo jogo pode aparecer em mais de uma fileira). */
  grupo: string;
};

// Matiz estável por título: jogo sem arte ganha um fundo próprio.
function matiz(texto: string): number {
  let h = 0;
  for (const c of texto) h = (h * 31 + c.charCodeAt(0)) % 360;
  return h;
}

export function GameCard({ jogo, formato, grupo }: Props) {
  const { t } = useTranslation();
  const h = matiz(jogo.titulo);

  // Pôster usa a capa; o card largo usa o fundo (banner), com a capa como reserva.
  const imagem = urlDaArte(formato === "poster" ? jogo.capa : (jogo.banner ?? jogo.capa));
  const logo = formato === "wide" && jogo.banner ? urlDaArte(jogo.logo) : null;
  const mostrarTitulo = !imagem || (formato === "wide" && !logo);

  const classes = ["game", formato, imagem && "com-arte", !jogo.instalado && "nao-instalado"].filter(Boolean).join(" ");

  return (
    <FocusCard
      label={jogo.titulo}
      focusKey={`${grupo}:${jogo.id}`}
      variant={classes}
      style={imagem ? undefined : { background: `linear-gradient(160deg, hsl(${h} 40% 30%), hsl(${h} 35% 12%))` }}
      onFocus={() => definirFundo(jogo)}
      onSelect={() => abrirTela({ tipo: "jogo", id: jogo.id })}
      opcoes={() => opcoesDoJogo(jogo, t)}
    >
      {imagem && <img className="game-arte" src={imagem} alt="" loading="lazy" />}
      {!imagem && <span className="game-loja">{origem(jogo)}</span>}
      {logo && <img className="game-logo" src={logo} alt="" loading="lazy" />}
      {mostrarTitulo && <span className="game-titulo">{jogo.titulo}</span>}
      {!jogo.instalado && <span className="game-estado">{t("jogo.naoInstalado")}</span>}
    </FocusCard>
  );
}
