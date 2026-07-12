import React from "react";
import type { NumberSelectorMode } from "@/bindings";
import { useSettings } from "../../hooks/useSettings";
import { Dropdown, type DropdownOption } from "../ui/Dropdown";
import { SettingContainer } from "../ui/SettingContainer";

interface NumberWordSelectorProps {
  grouped?: boolean;
  descriptionMode?: "inline" | "tooltip";
  experimentalDisabled?: boolean;
}

const NUMBER_SELECTOR_OPTIONS: DropdownOption[] = [
  { value: "off", label: "Off" },
  { value: "digits", label: "Type digits" },
  { value: "words", label: "Spell it out" },
];

export const NumberWordSelector: React.FC<NumberWordSelectorProps> = ({
  grouped = false,
  descriptionMode = "inline",
  experimentalDisabled = false,
}) => {
  const { getSetting, updateSetting, isUpdating } = useSettings();
  const selectedMode =
    getSetting("number_selector_mode") ||
    (getSetting("number_word_selector") ? "digits" : "off");

  return (
    <SettingContainer
      title="Number selector"
      description={
        experimentalDisabled
          ? "Turn on Experimental Features to use this option."
          : "Choose how Handy handles a transcription that is only a number."
      }
      descriptionMode={descriptionMode}
      grouped={grouped}
      disabled={experimentalDisabled}
      badgeText="Experimental"
    >
      <Dropdown
        options={NUMBER_SELECTOR_OPTIONS}
        selectedValue={selectedMode}
        onSelect={(value) =>
          updateSetting("number_selector_mode", value as NumberSelectorMode)
        }
        disabled={experimentalDisabled || isUpdating("number_selector_mode")}
      />
    </SettingContainer>
  );
};
