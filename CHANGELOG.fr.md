# Journal des modifications

## 0.4.0 · 2026-12-08

- Les réglages lient projets et tableaux comme Jira : une seule recherche trouve un tableau ou un projet Squadron, un tableau s’affiche dans plusieurs projets ou tout un groupe d’un coup, et vous retirez un tableau d’un projet depuis sa puce
- Les tableaux de la page de réglages se chargent de nouveau

## 0.3.0 · 2026-12-08

- Le bouton monday n’apparaît que dans les projets liés à des tableaux monday, nouveaux projets compris, sans rien masquer à la main
- Les boutons Masquer monday quittent le panneau : retirez le dernier tableau d’un projet pour enlever son bouton

## 0.2.0 · 2026-12-08

- Où monday s’affiche (vue d’ensemble, onglets, boutons, notifications système) se choisit dans Réglages › Extensions › monday.com › Où elle s’affiche : les options Afficher dans la vue d’ensemble et Notification système disparaissent, et un « désactivé » choisi avant n’est pas repris
- Un projet lié peut toujours garder ses notifications hors de la vue d’ensemble ou des notifications système
- Le bouton monday d’un projet compte les notifications non lues de ses tableaux
- Nécessite Squadron 0.84.0

## 0.1.2 · 2026-12-08

- La page monday et l’onglet Pour vous reçoivent vos notifications : monday refusait la date à partir de laquelle Squadron les demandait

## 0.1.1 · 2026-12-08

- Les tableaux se chargent de nouveau : monday les refusait sur les comptes au budget de 1 000 000 de points par minute
- Une erreur monday dit maintenant ce que monday a répondu et combien de temps attendre avant de réessayer

## 0.1.0 · 2026-12-08

- Première version : les éléments des tableaux monday liés à un projet à côté de ses agents, en liste ou en Kanban par statut ou par groupe
- Un élément montre ses colonnes, sa description, ses sous-éléments, ses éléments liés, ses fichiers et ses updates, et part vers un agent, un nouvel agent ou une consigne écrite par Haiku
- Une page monday dans le menu Extensions de l’en-tête liste vos notifications monday, et l’onglet Pour vous du panneau celles du projet
- Les agents reçoivent `monday_item`, `monday_file`, `monday_boards` et `monday_search`
- Plusieurs comptes monday à la fois, chacun avec son organisation et son utilisateur
