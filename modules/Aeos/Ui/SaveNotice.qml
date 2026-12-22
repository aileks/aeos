import Aeos.Settings

/** Shows a failed save beside the controls for these settings, such as "tiling.gap". */
Notice {
    required property list<string> settings
    text: settings.includes(Preferences.unsaved) ? Preferences.saveError : ""
}
