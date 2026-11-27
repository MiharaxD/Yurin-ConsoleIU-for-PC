import i18n from ".";

/** Texto de um erro do núcleo: código conhecido vira `erros.<codigo>`; o resto, a mensagem genérica. */
export function textoDoErro(erro: unknown): string {
  const codigo = String(erro);
  return i18n.exists(`erros.${codigo}`) ? i18n.t(`erros.${codigo}`) : i18n.t("erros.generico", { detalhe: codigo });
}
