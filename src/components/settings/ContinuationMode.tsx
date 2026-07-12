import React from "react";
import { useSettings } from "../../hooks/useSettings";
import { ToggleSwitch } from "../ui/ToggleSwitch";

interface ContinuationModeProps {
  grouped?: boolean;
  descriptionMode?: "inline" | "tooltip";
  experimentalDisabled?: boolean;
}

export const ContinuationMode: React.FC<ContinuationModeProps> = ({
  grouped = false,
  descriptionMode = "inline",
  experimentalDisabled = false,
}) => {
  const { getSetting, updateSetting, isUpdating } = useSettings();
  const enabled = getSetting("continuation_mode") || false;

  return (
    <ToggleSwitch
      checked={enabled}
      onChange={(checked) => updateSetting("continuation_mode", checked)}
      disabled={experimentalDisabled || isUpdating("continuation_mode")}
      label="Continuation mode"
      description={
        experimentalDisabled
          ? "Turn on Experimental Features to use this option."
          : "For editing in the middle of existing text, lowercases the first letter and removes trailing sentence punctuation from each transcription."
      }
      descriptionMode={descriptionMode}
      grouped={grouped}
      badgeText="Experimental"
    />
  );
};
