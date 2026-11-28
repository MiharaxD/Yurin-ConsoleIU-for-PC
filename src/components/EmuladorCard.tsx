import { useTranslation } from "react-i18next";
import { Gamepad2, Joystick, Pencil } from "lucide-react";
import { FocusCard } from "./FocusCard";
import { definirFundo } from "../library/fundo";
import type { Emulador } from "../library/api";
import { abrirTela } from "../navigation/telas";

type Props = {
  emulador: Emulador;
  /** Prefixo do focusKey (o mesmo emulador aparece no Início e na lista de emuladores). */
  grupo: string;
  onSelect: () => void;
};

// Card de uma plataforma: nome e quantos jogos a pasta de ROMs tem.
export function EmuladorCard({ emulador, grupo, onSelect }: Props) {
  const { t } = useTranslation();
  return (
    <FocusCard
      label={emulador.plataforma}
      focusKey={`${grupo}:${emulador.id}`}
      onFocus={() => definirFundo(null)}
      onSelect={onSelect}
      opcoes={() => ({
        titulo: emulador.plataforma,
        opcoes: () => [
          { id: "roms", rotulo: t("emuladores.verJogos"), icone: <Gamepad2 />, acao: () => abrirTela({ tipo: "plataforma", id: emulador.id }) },
          { id: "editar", rotulo: t("emuladores.editar"), icone: <Pencil />, acao: () => abrirTela({ tipo: "emulador", id: emulador.id }) },
        ],
      })}
    >
      <Joystick />
      <span className="card-titulo">{emulador.plataforma}</span>
      <span className="card-sub">{t("emuladores.roms", { count: emulador.roms })}</span>
    </FocusCard>
  );
}
