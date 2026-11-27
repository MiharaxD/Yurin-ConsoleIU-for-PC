import { useFocusable } from "@noriginmedia/norigin-spatial-navigation";
import { useTranslation } from "react-i18next";
import { confirmar, tocar } from "../feedback/sons";

type Props = {
  label: string;
  ligado: boolean;
  onChange: (ligado: boolean) => void;
  focusKey?: string;
};

// Linha de opção liga/desliga, com o estado escrito por extenso além do interruptor.
export function Toggle({ label, ligado, onChange, focusKey }: Props) {
  const { t } = useTranslation();
  const alternar = () => {
    onChange(!ligado);
    confirmar();
  };
  const { ref, focused, focusSelf } = useFocusable({ focusKey, onEnterPress: alternar, onFocus: () => {
      tocar("mover");
      ref.current?.scrollIntoView({ block: "nearest", behavior: "smooth" });
    },
  });

  return (
    <button
      ref={ref}
      type="button"
      tabIndex={-1}
      role="switch"
      aria-checked={ligado}
      className={focused ? "toggle focused" : "toggle"}
      onMouseEnter={() => focusSelf()}
      onClick={alternar}
    >
      <span>{label}</span>
      <span className="toggle-estado">
        {t(ligado ? "config.ligado" : "config.desligado")}
        <span className={ligado ? "switch on" : "switch"} aria-hidden="true" />
      </span>
    </button>
  );
}
