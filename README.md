# Bragi

Dictée vocale pour Omarchy, avec le modèle de son choix et sa propre clé. Bragi est le dieu nordique de la poésie et de l'éloquence, avec des runes gravées sur la langue.

Aujourd'hui, un seul modèle : **Gemini Transcribe 1**, de Google. Il enlève les « euh » et applique les corrections dites à voix haute (« à Gaillac, enfin non, à Albi » devient « à Albi »).

## Ce qui se passe quand on dicte

1. On maintient la touche de dictée. Omarchy lit `~/.config/omarchy/defaults/dictation` pour savoir quel moteur lancer. Si c'est `bragi`, il appelle `omarchy-dictation-bragi`, qui appelle `bragi start`.
2. `bragi` enregistre le micro par défaut avec PipeWire, et note la fenêtre active. La barre affiche l'onde en bas de cette fenêtre.
3. On relâche. `bragi` compresse l'audio et l'envoie à Google, avec le vocabulaire de Superwhisper.
4. Le texte est collé dans la fenêtre active à ce moment-là, puis le presse-papiers est remis comme avant.

Si Google ne répond pas, une notification prévient et Superwhisper transcrit le même enregistrement en local.

## Les fichiers

| Fichier | Rôle |
|---|---|
| `bin/bragi` | Tout le travail : enregistrer, envoyer, coller, changer de moteur |
| `bin/omarchy-dictation-bragi` | Le petit adaptateur qu'Omarchy appelle |
| `plugin/BarWidget.qml` | Le bouton de la barre : puce = Superwhisper, étoile = Bragi |
| `plugin/Service.qml` | L'onde affichée dans la fenêtre |
| `install.sh` | Installe le tout. À relancer après un changement dans `plugin/` |

## L'onde

Elle suit le micro réellement relié à l'enregistreur de Bragi : si elle bouge, ça enregistre.

- **Barres qui bougent** : il entend.
- **Barres plates** : il enregistre, mais n'entend rien.
- **Micro barré** : rien n'est enregistré.
- **Trois points** : le texte arrive.

## Réglages

En haut de `bin/bragi` : `MODE=smart` met au propre, mais peut supprimer une phrase jugée inutile. `MODE=verbatim` garde tout, « euh » compris.

La clé `GEMINI_API_KEY` est lue dans `~/.config/api-keys/env`. Elle n'est pas dans ce dossier.

## À savoir

- La voix part chez Google. L'audio est gardé en mémoire vive le temps de la transcription, puis supprimé.
- Il faut Omarchy, et Superwhisper pour le vocabulaire et le secours.
- Après un changement dans `plugin/`, si la barre montre encore l'ancienne version : `omarchy restart shell`.

## Désinstaller

```bash
echo superwhisper > ~/.config/omarchy/defaults/dictation
omarchy plugin disable toorop.bragi
rm -r ~/.config/omarchy/plugins/toorop.bragi ~/.local/state/bragi
rm ~/.local/bin/bragi ~/.local/bin/omarchy-dictation-bragi
```
