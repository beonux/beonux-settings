<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

# Paramètres système : guide

Ouvrez **Paramètres système** depuis le lanceur, ou en cliquant sur votre nom. À gauche se trouvent les pages. Le champ au-dessus trouve un réglage par son nom, en français ou en anglais. Les accents ne comptent pas.

## Pages

| Page | À quoi elle sert |
| :--- | :--- |
| Wi-Fi, Bluetooth, Réseau | Se connecter, associer des appareils, ajouter un VPN depuis un fichier WireGuard |
| Batterie et énergie | Charge, veille, mode d’énergie |
| Général | Nom de l’ordinateur, mises à jour, stockage, langue |
| À propos | Conditions, confidentialité, et tous ceux dont le travail est dans Beonux |
| Accessibilité, Apparence | Contraste, mouvement, pointeur, clair et sombre, taille et graisse du texte |
| Barre, Lanceur, Bureau et Dock | Ce que montre le bureau |
| Écrans | Taille, netteté, disposition |
| Fond d’écran | Une image pour le jour et une pour la nuit |
| Notifications, Son, Concentration, Temps d’écran | Ce qui peut vous interrompre |
| Écran de verrouillage, Confidentialité et sécurité, Utilisateurs | Qui peut entrer, et ce que les apps peuvent faire |
| Clés d’accès <!-- pas encore --> | Les clés d’accès que garde cet ordinateur |
| Outils des agents | Ce que les outils d’un agent peuvent faire, et ce qu’ils ont fait |
| Clavier, Souris et pavé tactile, Imprimantes | Appareils |
| Beonux AI, Apps, Extensions, Fenêtres | Le reste |

Une page que votre ordinateur ne peut pas encore utiliser n’est pas affichée.

## Si vous venez d’un autre système

Tapez le mot que vous connaissez dans le champ au-dessus des pages. Il trouve aussi les mots d’autres systèmes, comme « trackpad » et « dpi ». Rien n’est repris de l’autre système : choisissez ici de nouveau vos réglages.

| Vous connaissez | Ici |
| :--- | :--- |
| Windows : Affichage, macOS : Moniteurs | Écrans |
| Windows : Personnalisation, macOS : Apparence | Apparence, Fond d’écran, Bureau et Dock |
| Windows : Heure et langue, macOS : Langue et région | Général |
| Windows : Comptes, macOS : Utilisateurs et groupes | Utilisateurs |
| Windows Update, macOS : Mise à jour de logiciels | Général |
| macOS : Mission Control, GNOME : Multitâche | Fenêtres |
| KDE et macOS : Raccourcis clavier | Clavier |

## Ce qui se passe quand vous changez un réglage

- Ce qui ne concerne que vous compte aussitôt. Il n’y a pas de bouton pour enregistrer.
- Ce qui concerne tout l’ordinateur demande le mot de passe d’un administrateur. Si vous fermez cette question, rien n’est modifié.
- Un second écran étend le premier, qui a le Dock. **Utiliser comme** dans Écrans en fait l’écran principal.
- Une nouvelle place ou taille d’un écran demande s’il faut la garder. Sans réponse, elle revient en arrière après 15 secondes.

## Outils des agents

Un agent d’IA peut utiliser les outils d’autres programmes. Beonux enferme chaque programme et vous demande avant qu’un outil soit utilisé.

Chaque outil a un choix : **Me demander**, **Autoriser** ou **Refuser**. Un nouveau choix compte dès la prochaine utilisation, même pendant que l’agent travaille.

Pour ajouter un programme, appuyez sur **Ajouter** et écrivez-le comme dans un terminal. Dites quels dossiers il peut voir ou modifier, et s’il peut utiliser Internet. Vous voyez ses outils avant qu’un agent puisse s’en servir.

Un programme qui a changé depuis ne démarre pas sans votre accord, et la page le dit. **Tout arrêter** met fin à tous les outils à la fois. Un agent qui peut lancer lui-même des commandes peut contourner cette protection.

## Plus d’apps

**Apps** montre des programmes qui ne sont pas dans Beonux, avec ce que chacun télécharge. Un appui l’installe, un autre le retire. Cela continue quand vous fermez la fenêtre.

Un programme de son auteur est vérifié avant d’être installé. Un fichier qui n’est pas celui que nous connaissons est jeté.

## De quoi est fait Beonux

**À propos**, puis **Attributions**, montre tout ce qui est sur cet ordinateur. Tapez un nom, comme « wifi », ou posez une question. Votre question ne quitte pas l’ordinateur.

## Clavier

Tab va à chaque réglage. Les flèches parcourent les pages et les fonds d’écran. Espace ou Entrée utilise ce qui est encadré. F1 ouvre ce guide, et Ctrl Q quitte l’app.

## Où sont vos choix

| Quoi | Où |
| :--- | :--- |
| Fenêtres, touches, écrans | `~/.config/niri/beonux/` |
| Vos propres règles pour les fenêtres | `~/.config/niri/config.kdl`, où l’app n’ajoute que les lignes qui chargent ses fichiers |
| Barre, son, notifications | avec le bureau de Beonux |

Copiez le dossier pour le garder. Si vous le supprimez, ces réglages repartent de zéro.

## Quand quelque chose ne va pas

| Ce que vous voyez | Ce qui aide |
| :--- | :--- |
| Le bureau n’a pas répondu | Il ne fonctionne pas ou démarre à peine. Attendez un instant et rouvrez la page |
| Rien n’a été modifié | La question du mot de passe a été fermée |
| Il faut un administrateur | Ouvrez une session d’administrateur, ou demandez-lui |
| Une page est presque vide | Vous êtes sur un autre bureau, ou le service manque |

Pour le reste : [signalez-le](https://github.com/beonux/beonux-settings/issues).
