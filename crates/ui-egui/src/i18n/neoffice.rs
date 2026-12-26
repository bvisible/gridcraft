// //// Neoffice — added file (no upstream equivalent): Neoffice's own interface strings, kept out of upstream's catalogs.

//! The strings Neoffice added to GridCraft (the Nora assistant pane and its switch in File › Options,
//! the messages of the hosting page's bridge, see `apps/gridcraft-web/src/host.rs`, and the status bar's words that
//! upstream leaves in English, in four languages), kept outside
//! upstream's catalogs. [`super::Language::tr`] asks here when the language's own catalog has no entry
//! for a string, so an upstream merge never touches these, and a catalog that gains the same English
//! string wins over these tables.
//!
//! Three of the pane's buttons are asked with a context, `Nora|Allow`, `Nora|Undo` and `Nora|Stop`: upstream's catalogs
//! translate the bare words for other places (Japanese `Allow` is data validation's "type of input value"), and a
//! catalog's entry wins over these tables. The context never shows ([`super::Language::tr`] drops it). The
//! microphone's `Nora|Cancel` is asked the same way, for the opposite reason: upstream's catalogs have no entry for the
//! bare `Cancel` in most languages (French included), so the pane's own button is translated here.
//!
//! French is the first language here: Neoffice's customers read it, and its wording is WordCraft's
//! where the string is the same. Every other language of the interface has the same strings (all
//! Neoffice's translations are made by Haiku, the French then read against WordCraft's).

use super::Language;

/// Neoffice's strings in French (Swiss French, formal "vous"), English first. Every other table has the same
/// English strings, in the same order.
const FRENCH: &[(&str, &str)] = &[
    ("Couldn't save {name}: {error}", "Impossible d'enregistrer {name} : {error}"),
    ("This workbook is opened from the page that hosts the editor.", "Ce classeur est ouvert depuis la page qui héberge l'éditeur."),
    ("This workbook is open for reading only: you can't change it.", "Ce classeur est ouvert en lecture seule : vous ne pouvez pas le modifier."),
    ("Assistant", "Assistant"),
    ("Show the Nora assistant pane (experimental)", "Afficher le volet de l'assistant Nora (expérimental)"),
    ("Nora isn't available in this version yet", "Nora n'est pas encore disponible dans cette version"),
    ("New conversation", "Nouvelle conversation"),
    ("Nora|Undo", "Annuler"),
    ("Undo the last change Nora made to the workbook", "Annuler la dernière modification faite par Nora dans le classeur"),
    ("Ask Nora…", "Demander à Nora…"),
    ("Send", "Envoyer"),
    ("Nora is working…", "Nora travaille…"),
    ("Nora is thinking…", "Nora réfléchit…"),
    ("Nora is reading the workbook…", "Nora lit le classeur…"),
    ("Nora is editing the workbook…", "Nora modifie le classeur…"),
    ("Nora is finishing up…", "Nora termine…"),
    ("How can I help?", "Comment puis-je vous aider ?"),
    ("Undo this change", "Annuler cette modification"),
    ("Summarise this workbook", "Résumer ce classeur"),
    ("Explain the formulas", "Expliquer les formules"),
    ("Check the figures for errors", "Vérifier les chiffres"),
    ("File it with a customer or a project", "Classer chez un client ou sur un projet"),
    ("Dictate", "Dicter"),
    ("Stop and keep what you said", "Arrêter et garder ce que vous avez dit"),
    ("Writing down what you said…", "Nora écrit ce que vous avez dit…"),
    ("I did not hear anything. Try again, a little closer to the microphone.", "Je n'ai rien entendu. Réessayez, un peu plus près du micro."),
    ("The microphone is blocked. Allow it for this page, then try again.", "Le micro est bloqué. Autorisez-le pour cette page, puis réessayez."),
    ("No microphone found on this computer.", "Aucun micro n'a été trouvé sur cet ordinateur."),
    ("The dictation did not work. Try again, or type your request.", "La dictée n'a pas fonctionné. Réessayez ou écrivez votre demande."),
    ("Nora|Cancel", "Annuler"),
    (
        "Ask Nora to fill in, calculate, sort or format your workbook.",
        "Demandez à Nora de remplir, de calculer, de trier ou de mettre en forme votre classeur.",
    ),
    ("Nora wants to:", "Nora souhaite :"),
    ("Nora|Allow", "Autoriser"),
    ("Refuse", "Refuser"),
    ("Read the workbook", "Lire le classeur"),
    ("Run {command}", "Exécuter {command}"),
    ("Run {count} commands", "Exécuter {count} commandes"),
    ("Select \"{text}\"", "Sélectionner \"{text}\""),
    ("Type \"{text}\"", "Saisir \"{text}\""),
    ("Look at page {page}", "Consulter la page {page}"),
    ("Save the workbook", "Enregistrer le classeur"),
    ("Undo the last change", "Annuler la dernière modification"),
    ("There is nothing of Nora's to undo.", "Il n'y a aucune modification de Nora à annuler."),
    ("Nora's change was made in another workbook.", "La modification de Nora a été faite dans un autre classeur."),
    (
        "The workbook has changed since Nora's change: undo it step by step with Undo.",
        "Le classeur a changé depuis la modification de Nora : annulez-la étape par étape avec la commande Annuler.",
    ),
    ("Nora|Stop", "Arrêter"),
    ("Stopped.", "Arrêté."),
    ("Nora did not answer in time.", "Nora n'a pas répondu à temps."),
    (
        "This tab was in the background: Nora could not act in the workbook.",
        "L'onglet était en arrière-plan : Nora n'a pas pu agir dans le classeur.",
    ),
    ("Nora|Resume", "Reprendre"),
    ("Nora|Ask Nora", "Demander à Nora"),
    ("Nora|Nora, the Neoffice assistant", "Nora, l’assistante Neoffice"),
    (
        "Nothing was done in the workbook: Nora could not act in it in time. Ask again if you still need it.",
        "Rien n'a été fait dans le classeur : Nora n'a pas pu y agir à temps. Demandez à nouveau si vous en avez encore besoin.",
    ),
    (
        "Not all of this was done: part of it could not run in the workbook in time.",
        "Tout n'a pas été fait : une partie n'a pas pu être exécutée dans le classeur à temps.",
    ),
    ("Nora could not be reached. Check the connection and try again.", "Nora n'a pas pu être jointe. Vérifiez la connexion et réessayez."),
    ("Your session has expired. Sign in again.", "Votre session a expiré. Reconnectez-vous."),
    (
        "The server could not answer (error {status}). Try again in a moment.",
        "Le serveur n'a pas pu répondre (erreur {status}). Réessayez dans un instant.",
    ),
    ("Nora's answer could not be read.", "La réponse de Nora n'a pas pu être lue."),
    (
        "This workbook is protected by a password: GridCraft can't save it encrypted, so the original stays untouched in the Drive.",
        "Ce classeur est protégé par mot de passe : GridCraft ne sait pas l'enregistrer chiffré, l'original reste intact dans le Drive.",
    ),
    (
        "This workbook is reserved by its author and was opened read-only: GridCraft doesn't save over it, so the original stays untouched in the Drive.",
        "Ce classeur est réservé par son auteur et a été ouvert en lecture seule : GridCraft ne l'écrase pas, l'original reste intact dans le Drive.",
    ),
    (
        "The browser did not let the editor read the clipboard. Paste with Ctrl+V (⌘V on a Mac).",
        "Le navigateur n'a pas permis à l'éditeur de lire le presse-papiers. Collez avec Ctrl+V (⌘V sur Mac).",
    ),
];

/// The same in German.
const GERMAN: &[(&str, &str)] = &[
    ("Couldn't save {name}: {error}", "{name} konnte nicht gespeichert werden: {error}"),
    ("This workbook is opened from the page that hosts the editor.", "Diese Arbeitsmappe wird über die Seite geöffnet, die den Editor enthält."),
    ("This workbook is open for reading only: you can't change it.", "Diese Arbeitsmappe ist nur zum Lesen geöffnet: Sie können sie nicht ändern."),
    ("Assistant", "Assistent"),
    ("Show the Nora assistant pane (experimental)", "Nora-Assistenzbereich anzeigen (experimentell)"),
    ("Nora isn't available in this version yet", "Nora ist in dieser Version noch nicht verfügbar"),
    ("New conversation", "Neue Unterhaltung"),
    ("Nora|Undo", "Rückgängig"),
    ("Undo the last change Nora made to the workbook", "Die letzte Änderung von Nora an der Arbeitsmappe rückgängig machen"),
    ("Ask Nora…", "Nora fragen…"),
    ("Send", "Senden"),
    ("Nora is working…", "Nora arbeitet…"),
    ("Nora is thinking…", "Nora denkt nach…"),
    ("Nora is reading the workbook…", "Nora liest die Arbeitsmappe…"),
    ("Nora is editing the workbook…", "Nora bearbeitet die Arbeitsmappe…"),
    ("Nora is finishing up…", "Nora schließt gerade ab…"),
    ("How can I help?", "Wie kann ich helfen?"),
    ("Undo this change", "Diese Änderung rückgängig machen"),
    ("Summarise this workbook", "Diese Arbeitsmappe zusammenfassen"),
    ("Explain the formulas", "Die Formeln erklären"),
    ("Check the figures for errors", "Zahlen auf Fehler prüfen"),
    ("File it with a customer or a project", "Bei einem Kunden oder Projekt ablegen"),
    ("Dictate", "Diktieren"),
    ("Stop and keep what you said", "Stoppen und das Gesagte behalten"),
    ("Writing down what you said…", "Nora schreibt das Gesagte auf…"),
    (
        "I did not hear anything. Try again, a little closer to the microphone.",
        "Ich habe nichts gehört. Versuchen Sie es erneut, etwas näher am Mikrofon.",
    ),
    (
        "The microphone is blocked. Allow it for this page, then try again.",
        "Das Mikrofon ist blockiert. Erlauben Sie den Zugriff für diese Seite und versuchen Sie es erneut.",
    ),
    ("No microphone found on this computer.", "Auf diesem Computer wurde kein Mikrofon gefunden."),
    (
        "The dictation did not work. Try again, or type your request.",
        "Das Diktat hat nicht funktioniert. Versuchen Sie es erneut oder geben Sie Ihre Anfrage ein.",
    ),
    ("Nora|Cancel", "Abbrechen"),
    (
        "Ask Nora to fill in, calculate, sort or format your workbook.",
        "Bitten Sie Nora, Ihre Arbeitsmappe auszufüllen, zu berechnen, zu sortieren oder zu formatieren.",
    ),
    ("Nora wants to:", "Nora möchte:"),
    ("Nora|Allow", "Zulassen"),
    ("Refuse", "Ablehnen"),
    ("Read the workbook", "Arbeitsmappe lesen"),
    ("Run {command}", "{command} ausführen"),
    ("Run {count} commands", "{count} Befehle ausführen"),
    ("Select \"{text}\"", "„{text}“ auswählen"),
    ("Type \"{text}\"", "„{text}“ eingeben"),
    ("Look at page {page}", "Seite {page} ansehen"),
    ("Save the workbook", "Arbeitsmappe speichern"),
    ("Undo the last change", "Letzte Änderung rückgängig machen"),
    ("There is nothing of Nora's to undo.", "Es gibt keine Änderung von Nora mehr, die rückgängig gemacht werden kann."),
    ("Nora's change was made in another workbook.", "Die Änderung von Nora wurde in einer anderen Arbeitsmappe vorgenommen."),
    (
        "The workbook has changed since Nora's change: undo it step by step with Undo.",
        "Die Arbeitsmappe hat sich seit Noras Änderung verändert: Nehmen Sie diese Schritt für Schritt mit dem Befehl Rückgängig zurück.",
    ),
    ("Nora|Stop", "Stoppen"),
    ("Stopped.", "Gestoppt."),
    ("Nora did not answer in time.", "Nora hat nicht rechtzeitig geantwortet."),
    (
        "This tab was in the background: Nora could not act in the workbook.",
        "Dieser Tab war im Hintergrund: Nora konnte in der Arbeitsmappe nichts tun.",
    ),
    ("Nora|Resume", "Fortsetzen"),
    ("Nora|Ask Nora", "Nora fragen"),
    ("Nora|Nora, the Neoffice assistant", "Nora, die Neoffice-Assistentin"),
    (
        "Nothing was done in the workbook: Nora could not act in it in time. Ask again if you still need it.",
        "Nichts wurde in der Arbeitsmappe getan: Nora konnte nicht rechtzeitig darin handeln. Fragen Sie erneut, falls Sie es noch benötigen.",
    ),
    (
        "Not all of this was done: part of it could not run in the workbook in time.",
        "Nicht alles wurde ausgeführt: Ein Teil konnte in der Arbeitsmappe nicht rechtzeitig ausgeführt werden.",
    ),
    (
        "Nora could not be reached. Check the connection and try again.",
        "Nora war nicht erreichbar. Prüfen Sie die Verbindung und versuchen Sie es erneut.",
    ),
    ("Your session has expired. Sign in again.", "Ihre Sitzung ist abgelaufen. Bitte melden Sie sich erneut an."),
    (
        "The server could not answer (error {status}). Try again in a moment.",
        "Der Server konnte nicht antworten (Fehler {status}). Versuchen Sie es in einem Moment erneut.",
    ),
    ("Nora's answer could not be read.", "Die Antwort von Nora konnte nicht gelesen werden."),
    (
        "This workbook is protected by a password: GridCraft can't save it encrypted, so the original stays untouched in the Drive.",
        "Diese Arbeitsmappe ist durch ein Passwort geschützt: GridCraft kann sie nicht verschlüsselt speichern, daher bleibt das Original unverändert im Drive.",
    ),
    (
        "This workbook is reserved by its author and was opened read-only: GridCraft doesn't save over it, so the original stays untouched in the Drive.",
        "Diese Arbeitsmappe ist von ihrem Autor reserviert und schreibgeschützt geöffnet: GridCraft überschreibt sie nicht, daher bleibt das Original im Drive unverändert.",
    ),
    (
        "The browser did not let the editor read the clipboard. Paste with Ctrl+V (⌘V on a Mac).",
        "Der Browser hat dem Editor nicht erlaubt, die Zwischenablage zu lesen. Fügen Sie mit Ctrl+V (⌘V auf dem Mac) ein.",
    ),
];

/// The same in Spanish.
const SPANISH: &[(&str, &str)] = &[
    ("Couldn't save {name}: {error}", "No se pudo guardar {name}: {error}"),
    ("This workbook is opened from the page that hosts the editor.", "Este libro se abre desde la página que aloja el editor."),
    ("This workbook is open for reading only: you can't change it.", "Este libro está abierto solo para lectura: no puede modificarlo."),
    ("Assistant", "Asistente"),
    ("Show the Nora assistant pane (experimental)", "Mostrar el panel del asistente Nora (experimental)"),
    ("Nora isn't available in this version yet", "Nora todavía no está disponible en esta versión"),
    ("New conversation", "Nueva conversación"),
    ("Nora|Undo", "Deshacer"),
    ("Undo the last change Nora made to the workbook", "Deshacer el último cambio que Nora hizo en el libro"),
    ("Ask Nora…", "Preguntar a Nora…"),
    ("Send", "Enviar"),
    ("Nora is working…", "Nora está trabajando…"),
    ("Nora is thinking…", "Nora está pensando…"),
    ("Nora is reading the workbook…", "Nora está leyendo el libro…"),
    ("Nora is editing the workbook…", "Nora está editando el libro…"),
    ("Nora is finishing up…", "Nora está terminando…"),
    ("How can I help?", "¿En qué puedo ayudarle?"),
    ("Undo this change", "Deshacer este cambio"),
    ("Summarise this workbook", "Resumir este libro"),
    ("Explain the formulas", "Explicar las fórmulas"),
    ("Check the figures for errors", "Revisar las cifras por si hay errores"),
    ("File it with a customer or a project", "Archivar en un cliente o en un proyecto"),
    ("Dictate", "Dictar"),
    ("Stop and keep what you said", "Detener y conservar lo que dijo"),
    ("Writing down what you said…", "Anotando lo que dijo…"),
    (
        "I did not hear anything. Try again, a little closer to the microphone.",
        "No he oído nada. Inténtelo de nuevo, un poco más cerca del micrófono.",
    ),
    (
        "The microphone is blocked. Allow it for this page, then try again.",
        "El micrófono está bloqueado. Permítalo para esta página e inténtelo de nuevo.",
    ),
    ("No microphone found on this computer.", "No se ha encontrado ningún micrófono en este equipo."),
    ("The dictation did not work. Try again, or type your request.", "El dictado no funcionó. Inténtelo de nuevo o escriba su petición."),
    ("Nora|Cancel", "Cancelar"),
    ("Ask Nora to fill in, calculate, sort or format your workbook.", "Pida a Nora que rellene, calcule, ordene o dé formato a su libro."),
    ("Nora wants to:", "Nora quiere:"),
    ("Nora|Allow", "Permitir"),
    ("Refuse", "Rechazar"),
    ("Read the workbook", "Leer el libro"),
    ("Run {command}", "Ejecutar {command}"),
    ("Run {count} commands", "Ejecutar {count} comandos"),
    ("Select \"{text}\"", "Seleccionar «{text}»"),
    ("Type \"{text}\"", "Escribir «{text}»"),
    ("Look at page {page}", "Ver la página {page}"),
    ("Save the workbook", "Guardar el libro"),
    ("Undo the last change", "Deshacer el último cambio"),
    ("There is nothing of Nora's to undo.", "No queda ningún cambio de Nora por deshacer."),
    ("Nora's change was made in another workbook.", "El cambio de Nora se realizó en otro libro."),
    (
        "The workbook has changed since Nora's change: undo it step by step with Undo.",
        "El libro ha cambiado desde el cambio de Nora: deshágalo paso a paso con el comando Deshacer.",
    ),
    ("Nora|Stop", "Detener"),
    ("Stopped.", "Detenido."),
    ("Nora did not answer in time.", "Nora no respondió a tiempo."),
    (
        "This tab was in the background: Nora could not act in the workbook.",
        "Esta pestaña estaba en segundo plano: Nora no pudo actuar en el libro de cálculo.",
    ),
    ("Nora|Resume", "Reintentar"),
    ("Nora|Ask Nora", "Preguntar a Nora"),
    ("Nora|Nora, the Neoffice assistant", "Nora, la asistente de Neoffice"),
    (
        "Nothing was done in the workbook: Nora could not act in it in time. Ask again if you still need it.",
        "No se hizo nada en el libro de cálculo: Nora no pudo actuar en él a tiempo. Vuelva a pedirlo si todavía lo necesita.",
    ),
    (
        "Not all of this was done: part of it could not run in the workbook in time.",
        "No se completó todo: una parte no pudo ejecutarse a tiempo en el libro de cálculo.",
    ),
    ("Nora could not be reached. Check the connection and try again.", "No se pudo contactar con Nora. Compruebe la conexión y vuelva a intentarlo."),
    ("Your session has expired. Sign in again.", "Su sesión ha caducado. Inicie sesión de nuevo."),
    (
        "The server could not answer (error {status}). Try again in a moment.",
        "El servidor no pudo responder (error {status}). Inténtelo de nuevo en unos instantes.",
    ),
    ("Nora's answer could not be read.", "No se pudo leer la respuesta de Nora."),
    (
        "This workbook is protected by a password: GridCraft can't save it encrypted, so the original stays untouched in the Drive.",
        "Este libro está protegido con contraseña: GridCraft no puede guardarlo cifrado, así que el original permanece intacto en el Drive.",
    ),
    (
        "This workbook is reserved by its author and was opened read-only: GridCraft doesn't save over it, so the original stays untouched in the Drive.",
        "Este libro está reservado por su autor y se abrió en solo lectura: GridCraft no lo sobrescribe, así que el original permanece intacto en Drive.",
    ),
    (
        "The browser did not let the editor read the clipboard. Paste with Ctrl+V (⌘V on a Mac).",
        "El navegador no permitió al editor leer el portapapeles. Pegue con Ctrl+V (⌘V en Mac).",
    ),
];

/// The same in Brazilian Portuguese.
const PORTUGUESE: &[(&str, &str)] = &[
    ("Couldn't save {name}: {error}", "Não foi possível salvar {name}: {error}"),
    ("This workbook is opened from the page that hosts the editor.", "Esta pasta de trabalho é aberta a partir da página que hospeda o editor."),
    (
        "This workbook is open for reading only: you can't change it.",
        "Esta pasta de trabalho está aberta somente para leitura: não é possível alterá-la.",
    ),
    ("Assistant", "Assistente"),
    ("Show the Nora assistant pane (experimental)", "Mostrar o painel do assistente Nora (experimental)"),
    ("Nora isn't available in this version yet", "A Nora ainda não está disponível nesta versão"),
    ("New conversation", "Nova conversa"),
    ("Nora|Undo", "Desfazer"),
    ("Undo the last change Nora made to the workbook", "Desfazer a última alteração feita pela Nora na pasta de trabalho"),
    ("Ask Nora…", "Pergunte à Nora…"),
    ("Send", "Enviar"),
    ("Nora is working…", "A Nora está trabalhando…"),
    ("Nora is thinking…", "A Nora está pensando…"),
    ("Nora is reading the workbook…", "A Nora está lendo a pasta de trabalho…"),
    ("Nora is editing the workbook…", "A Nora está editando a pasta de trabalho…"),
    ("Nora is finishing up…", "A Nora está finalizando…"),
    ("How can I help?", "Como posso ajudar?"),
    ("Undo this change", "Desfazer esta alteração"),
    ("Summarise this workbook", "Resumir esta pasta de trabalho"),
    ("Explain the formulas", "Explicar as fórmulas"),
    ("Check the figures for errors", "Verificar erros nos números"),
    ("File it with a customer or a project", "Arquivar em um cliente ou em um projeto"),
    ("Dictate", "Ditar"),
    ("Stop and keep what you said", "Parar e manter o que você disse"),
    ("Writing down what you said…", "Anotando o que você disse…"),
    ("I did not hear anything. Try again, a little closer to the microphone.", "Não ouvi nada. Tente novamente, um pouco mais perto do microfone."),
    (
        "The microphone is blocked. Allow it for this page, then try again.",
        "O microfone está bloqueado. Permita o acesso para esta página e tente novamente.",
    ),
    ("No microphone found on this computer.", "Nenhum microfone encontrado neste computador."),
    ("The dictation did not work. Try again, or type your request.", "O ditado não funcionou. Tente novamente ou digite seu pedido."),
    ("Nora|Cancel", "Cancelar"),
    (
        "Ask Nora to fill in, calculate, sort or format your workbook.",
        "Peça à Nora para preencher, calcular, ordenar ou formatar sua pasta de trabalho.",
    ),
    ("Nora wants to:", "A Nora quer:"),
    ("Nora|Allow", "Permitir"),
    ("Refuse", "Recusar"),
    ("Read the workbook", "Ler a pasta de trabalho"),
    ("Run {command}", "Executar {command}"),
    ("Run {count} commands", "Executar {count} comandos"),
    ("Select \"{text}\"", "Selecionar “{text}”"),
    ("Type \"{text}\"", "Digitar “{text}”"),
    ("Look at page {page}", "Ver a página {page}"),
    ("Save the workbook", "Salvar a pasta de trabalho"),
    ("Undo the last change", "Desfazer a última alteração"),
    ("There is nothing of Nora's to undo.", "Não há nenhuma alteração da Nora para desfazer."),
    ("Nora's change was made in another workbook.", "A alteração da Nora foi feita em outra pasta de trabalho."),
    (
        "The workbook has changed since Nora's change: undo it step by step with Undo.",
        "A pasta de trabalho foi alterada depois da alteração feita pela Nora: desfaça-a passo a passo com o comando Desfazer.",
    ),
    ("Nora|Stop", "Parar"),
    ("Stopped.", "Interrompido."),
    ("Nora did not answer in time.", "A Nora não respondeu a tempo."),
    ("This tab was in the background: Nora could not act in the workbook.", "Esta aba estava em segundo plano: a Nora não pôde agir na planilha."),
    ("Nora|Resume", "Retomar"),
    ("Nora|Ask Nora", "Perguntar à Nora"),
    ("Nora|Nora, the Neoffice assistant", "Nora, a assistente Neoffice"),
    (
        "Nothing was done in the workbook: Nora could not act in it in time. Ask again if you still need it.",
        "Nada foi feito na planilha: a Nora não pôde agir nela a tempo. Peça novamente se ainda precisar.",
    ),
    (
        "Not all of this was done: part of it could not run in the workbook in time.",
        "Nem tudo foi feito: parte não pôde ser executada na planilha a tempo.",
    ),
    ("Nora could not be reached. Check the connection and try again.", "Não foi possível conectar à Nora. Verifique a conexão e tente novamente."),
    ("Your session has expired. Sign in again.", "Sua sessão expirou. Entre novamente."),
    (
        "The server could not answer (error {status}). Try again in a moment.",
        "O servidor não conseguiu responder (erro {status}). Tente novamente em instantes.",
    ),
    ("Nora's answer could not be read.", "Não foi possível ler a resposta da Nora."),
    (
        "This workbook is protected by a password: GridCraft can't save it encrypted, so the original stays untouched in the Drive.",
        "Esta pasta de trabalho está protegida por senha: o GridCraft não consegue salvá-la criptografada, então o original permanece intacto no Drive.",
    ),
    (
        "This workbook is reserved by its author and was opened read-only: GridCraft doesn't save over it, so the original stays untouched in the Drive.",
        "Esta pasta de trabalho está reservada pelo autor e foi aberta somente leitura: o GridCraft não a sobrescreve, e o original permanece intacto no Drive.",
    ),
    (
        "The browser did not let the editor read the clipboard. Paste with Ctrl+V (⌘V on a Mac).",
        "O navegador não permitiu que o editor lesse a área de transferência. Cole com Ctrl+V (⌘V no Mac).",
    ),
];

/// The same in Russian.
const RUSSIAN: &[(&str, &str)] = &[
    ("Couldn't save {name}: {error}", "Не удалось сохранить {name}: {error}"),
    ("This workbook is opened from the page that hosts the editor.", "Эта книга открыта со страницы, на которой размещён редактор."),
    ("This workbook is open for reading only: you can't change it.", "Эта книга открыта только для чтения: её нельзя изменить."),
    ("Assistant", "Помощник"),
    ("Show the Nora assistant pane (experimental)", "Показывать панель помощника Nora (экспериментально)"),
    ("Nora isn't available in this version yet", "Nora пока недоступна в этой версии"),
    ("New conversation", "Новый диалог"),
    ("Nora|Undo", "Отменить"),
    ("Undo the last change Nora made to the workbook", "Отменить последнее изменение, внесённое Nora в книгу"),
    ("Ask Nora…", "Спросите Nora…"),
    ("Send", "Отправить"),
    ("Nora is working…", "Nora работает…"),
    ("Nora is thinking…", "Nora думает…"),
    ("Nora is reading the workbook…", "Nora читает книгу…"),
    ("Nora is editing the workbook…", "Nora редактирует книгу…"),
    ("Nora is finishing up…", "Nora заканчивает…"),
    ("How can I help?", "Чем могу помочь?"),
    ("Undo this change", "Отменить это изменение"),
    ("Summarise this workbook", "Кратко описать эту книгу"),
    ("Explain the formulas", "Объяснить формулы"),
    ("Check the figures for errors", "Проверить цифры на ошибки"),
    ("File it with a customer or a project", "Поместить к клиенту или в проект"),
    ("Dictate", "Диктовать"),
    ("Stop and keep what you said", "Остановить и сохранить сказанное"),
    ("Writing down what you said…", "Nora записывает то, что вы сказали…"),
    (
        "I did not hear anything. Try again, a little closer to the microphone.",
        "Ничего не удалось расслышать. Попробуйте ещё раз, ближе к микрофону.",
    ),
    (
        "The microphone is blocked. Allow it for this page, then try again.",
        "Микрофон заблокирован. Разрешите доступ для этой страницы и попробуйте снова.",
    ),
    ("No microphone found on this computer.", "На этом компьютере микрофон не найден."),
    ("The dictation did not work. Try again, or type your request.", "Диктовка не сработала. Попробуйте ещё раз или введите запрос."),
    ("Nora|Cancel", "Отмена"),
    (
        "Ask Nora to fill in, calculate, sort or format your workbook.",
        "Попросите Nora заполнить, вычислить, отсортировать или отформатировать вашу книгу.",
    ),
    ("Nora wants to:", "Nora хочет:"),
    ("Nora|Allow", "Разрешить"),
    ("Refuse", "Отклонить"),
    ("Read the workbook", "Прочитать книгу"),
    ("Run {command}", "Выполнить {command}"),
    ("Run {count} commands", "Выполнить команды ({count})"),
    ("Select \"{text}\"", "Выбрать «{text}»"),
    ("Type \"{text}\"", "Ввести «{text}»"),
    ("Look at page {page}", "Посмотреть страницу {page}"),
    ("Save the workbook", "Сохранить книгу"),
    ("Undo the last change", "Отменить последнее изменение"),
    ("There is nothing of Nora's to undo.", "Нет изменений Nora, которые можно отменить."),
    ("Nora's change was made in another workbook.", "Изменение Nora было сделано в другой книге."),
    (
        "The workbook has changed since Nora's change: undo it step by step with Undo.",
        "Книга была изменена после изменения, сделанного Nora: отменяйте его шаг за шагом с помощью команды «Отменить».",
    ),
    ("Nora|Stop", "Остановить"),
    ("Stopped.", "Остановлено."),
    ("Nora did not answer in time.", "Nora не ответила вовремя."),
    (
        "This tab was in the background: Nora could not act in the workbook.",
        "Эта вкладка была в фоновом режиме: Nora не могла выполнить действие в книге.",
    ),
    ("Nora|Resume", "Повторить"),
    ("Nora|Ask Nora", "Спросить Nora"),
    ("Nora|Nora, the Neoffice assistant", "Nora, ассистентка Neoffice"),
    (
        "Nothing was done in the workbook: Nora could not act in it in time. Ask again if you still need it.",
        "В книге ничего не было сделано: Nora не смогла выполнить действие в ней вовремя. Повторите запрос, если он вам ещё нужен.",
    ),
    (
        "Not all of this was done: part of it could not run in the workbook in time.",
        "Сделано не всё: часть действий не удалось выполнить в книге вовремя.",
    ),
    ("Nora could not be reached. Check the connection and try again.", "Не удалось связаться с Nora. Проверьте подключение и повторите попытку."),
    ("Your session has expired. Sign in again.", "Ваш сеанс истёк. Войдите снова."),
    (
        "The server could not answer (error {status}). Try again in a moment.",
        "Сервер не смог ответить (ошибка {status}). Повторите попытку через некоторое время.",
    ),
    ("Nora's answer could not be read.", "Не удалось прочитать ответ Nora."),
    (
        "This workbook is protected by a password: GridCraft can't save it encrypted, so the original stays untouched in the Drive.",
        "Эта книга защищена паролем: GridCraft не может сохранить её в зашифрованном виде, поэтому оригинал в Drive остаётся без изменений.",
    ),
    (
        "This workbook is reserved by its author and was opened read-only: GridCraft doesn't save over it, so the original stays untouched in the Drive.",
        "Эта книга зарезервирована её автором и открыта только для чтения: GridCraft не перезаписывает её, поэтому оригинал в Drive остаётся без изменений.",
    ),
    (
        "The browser did not let the editor read the clipboard. Paste with Ctrl+V (⌘V on a Mac).",
        "Браузер не разрешил редактору прочитать буфер обмена. Вставьте с помощью Ctrl+V (⌘V на Mac).",
    ),
];

/// The same in Czech.
const CZECH: &[(&str, &str)] = &[
    ("Couldn't save {name}: {error}", "Nepodařilo se uložit {name}: {error}"),
    ("This workbook is opened from the page that hosts the editor.", "Tento sešit je otevřen ze stránky, na které je editor vložen."),
    ("This workbook is open for reading only: you can't change it.", "Tento sešit je otevřen pouze pro čtení: nelze jej změnit."),
    ("Assistant", "Asistent"),
    ("Show the Nora assistant pane (experimental)", "Zobrazit panel asistenta Nory (experimentální)"),
    ("Nora isn't available in this version yet", "Nora zatím není v této verzi k dispozici"),
    ("New conversation", "Nová konverzace"),
    ("Nora|Undo", "Zpět"),
    ("Undo the last change Nora made to the workbook", "Vrátit poslední změnu, kterou Nora provedla v sešitu"),
    ("Ask Nora…", "Zeptejte se Nory…"),
    ("Send", "Odeslat"),
    ("Nora is working…", "Nora pracuje…"),
    ("Nora is thinking…", "Nora přemýšlí…"),
    ("Nora is reading the workbook…", "Nora čte sešit…"),
    ("Nora is editing the workbook…", "Nora upravuje sešit…"),
    ("Nora is finishing up…", "Nora dokončuje…"),
    ("How can I help?", "Jak mohu pomoci?"),
    ("Undo this change", "Vrátit tuto změnu"),
    ("Summarise this workbook", "Shrnout tento sešit"),
    ("Explain the formulas", "Vysvětlit vzorce"),
    ("Check the figures for errors", "Zkontrolovat čísla, zda neobsahují chyby"),
    ("File it with a customer or a project", "Zařadit ke klientovi nebo do projektu"),
    ("Dictate", "Diktovat"),
    ("Stop and keep what you said", "Zastavit a ponechat nadiktované"),
    ("Writing down what you said…", "Zapisuje se, co bylo řečeno…"),
    ("I did not hear anything. Try again, a little closer to the microphone.", "Nic nebylo slyšet. Zkuste to znovu, o trochu blíž k mikrofonu."),
    (
        "The microphone is blocked. Allow it for this page, then try again.",
        "Mikrofon je zablokovaný. Povolte jej pro tuto stránku a zkuste to znovu.",
    ),
    ("No microphone found on this computer.", "Na tomto počítači nebyl nalezen žádný mikrofon."),
    ("The dictation did not work. Try again, or type your request.", "Diktování se nepodařilo. Zkuste to znovu, nebo napište svůj požadavek."),
    ("Nora|Cancel", "Zrušit"),
    ("Ask Nora to fill in, calculate, sort or format your workbook.", "Požádejte Noru, ať vyplní, spočítá, seřadí nebo naformátuje váš sešit."),
    ("Nora wants to:", "Nora chce:"),
    ("Nora|Allow", "Povolit"),
    ("Refuse", "Odmítnout"),
    ("Read the workbook", "Číst sešit"),
    ("Run {command}", "Spustit {command}"),
    ("Run {count} commands", "Spustit příkazy ({count})"),
    ("Select \"{text}\"", "Vybrat „{text}“"),
    ("Type \"{text}\"", "Napsat „{text}“"),
    ("Look at page {page}", "Podívat se na stránku {page}"),
    ("Save the workbook", "Uložit sešit"),
    ("Undo the last change", "Vrátit poslední změnu"),
    ("There is nothing of Nora's to undo.", "Není žádná změna Nory, kterou by bylo možné vrátit."),
    ("Nora's change was made in another workbook.", "Změna Nory byla provedena v jiném sešitu."),
    (
        "The workbook has changed since Nora's change: undo it step by step with Undo.",
        "Sešit se změnil po změně, kterou provedla Nora: vraťte ji krok za krokem pomocí příkazu Zpět.",
    ),
    ("Nora|Stop", "Zastavit"),
    ("Stopped.", "Zastaveno."),
    ("Nora did not answer in time.", "Nora neodpověděla včas."),
    ("This tab was in the background: Nora could not act in the workbook.", "Tato karta byla na pozadí: Nora nemohla v sešitu provést akci."),
    ("Nora|Resume", "Pokračovat"),
    ("Nora|Ask Nora", "Zeptat se Nory"),
    ("Nora|Nora, the Neoffice assistant", "Nora, asistentka Neoffice"),
    (
        "Nothing was done in the workbook: Nora could not act in it in time. Ask again if you still need it.",
        "V sešitu nebylo nic provedeno: Nora v něm nestihla jednat včas. Zadejte to znovu, pokud to ještě potřebujete.",
    ),
    (
        "Not all of this was done: part of it could not run in the workbook in time.",
        "Nebylo provedeno všechno: část se v sešitu nepodařilo včas spustit.",
    ),
    ("Nora could not be reached. Check the connection and try again.", "Nora není dostupná. Zkontrolujte připojení a zkuste to znovu."),
    ("Your session has expired. Sign in again.", "Vaše relace vypršela. Přihlaste se znovu."),
    ("The server could not answer (error {status}). Try again in a moment.", "Server nemohl odpovědět (chyba {status}). Zkuste to za chvíli znovu."),
    ("Nora's answer could not be read.", "Odpověď Nory nebylo možné přečíst."),
    (
        "This workbook is protected by a password: GridCraft can't save it encrypted, so the original stays untouched in the Drive.",
        "Tento sešit je chráněn heslem: GridCraft jej nedokáže uložit šifrovaně, takže originál na Drive zůstane nedotčen.",
    ),
    (
        "This workbook is reserved by its author and was opened read-only: GridCraft doesn't save over it, so the original stays untouched in the Drive.",
        "Tento sešit si rezervoval jeho autor a byl otevřen jen pro čtení: GridCraft ho nepřepisuje, takže původní soubor na Drive zůstává nedotčen.",
    ),
    (
        "The browser did not let the editor read the clipboard. Paste with Ctrl+V (⌘V on a Mac).",
        "Prohlížeč editoru nedovolil číst schránku. Vložte pomocí Ctrl+V (⌘V na Macu).",
    ),
];

/// The same in Japanese.
const JAPANESE: &[(&str, &str)] = &[
    ("Couldn't save {name}: {error}", "{name} を保存できませんでした：{error}"),
    ("This workbook is opened from the page that hosts the editor.", "このブックは、エディターを埋め込んだページから開かれています。"),
    ("This workbook is open for reading only: you can't change it.", "このブックは読み取り専用で開かれています。変更することはできません。"),
    ("Assistant", "アシスタント"),
    ("Show the Nora assistant pane (experimental)", "Nora アシスタントパネルを表示する（実験的）"),
    ("Nora isn't available in this version yet", "Nora はこのバージョンではまだ利用できません"),
    ("New conversation", "新しい会話"),
    ("Nora|Undo", "元に戻す"),
    ("Undo the last change Nora made to the workbook", "Nora がブックに加えた最後の変更を元に戻す"),
    ("Ask Nora…", "Nora に質問…"),
    ("Send", "送信"),
    ("Nora is working…", "Nora が処理中…"),
    ("Nora is thinking…", "Nora が考えています…"),
    ("Nora is reading the workbook…", "Nora がブックを読んでいます…"),
    ("Nora is editing the workbook…", "Nora がブックを編集しています…"),
    ("Nora is finishing up…", "Nora がまもなく完了します…"),
    ("How can I help?", "何かお手伝いできることはありますか？"),
    ("Undo this change", "この変更を元に戻す"),
    ("Summarise this workbook", "このブックを要約"),
    ("Explain the formulas", "数式を説明"),
    ("Check the figures for errors", "数値にエラーがないか確認"),
    ("File it with a customer or a project", "顧客またはプロジェクトに分類"),
    ("Dictate", "音声入力"),
    ("Stop and keep what you said", "停止して、話した内容を残す"),
    ("Writing down what you said…", "話した内容を書き起こしています…"),
    (
        "I did not hear anything. Try again, a little closer to the microphone.",
        "音声が聞き取れませんでした。マイクにもう少し近づけて、もう一度お試しください。",
    ),
    (
        "The microphone is blocked. Allow it for this page, then try again.",
        "マイクがブロックされています。このページでのマイクの使用を許可してから、もう一度お試しください。",
    ),
    ("No microphone found on this computer.", "このコンピューターにマイクが見つかりません。"),
    (
        "The dictation did not work. Try again, or type your request.",
        "音声入力できませんでした。もう一度お試しいただくか、リクエストを入力してください。",
    ),
    ("Nora|Cancel", "キャンセル"),
    ("Ask Nora to fill in, calculate, sort or format your workbook.", "Nora に、ブックへの入力、計算、並べ替え、書式設定を依頼してください。"),
    ("Nora wants to:", "Nora が次の操作を実行しようとしています："),
    ("Nora|Allow", "許可"),
    ("Refuse", "拒否"),
    ("Read the workbook", "ブックを読み取る"),
    ("Run {command}", "{command} を実行"),
    ("Run {count} commands", "{count} 件のコマンドを実行"),
    ("Select \"{text}\"", "「{text}」を選択"),
    ("Type \"{text}\"", "「{text}」を入力"),
    ("Look at page {page}", "ページ {page} を表示"),
    ("Save the workbook", "ブックを保存"),
    ("Undo the last change", "最後の変更を元に戻す"),
    ("There is nothing of Nora's to undo.", "取り消せる Nora の変更はありません。"),
    ("Nora's change was made in another workbook.", "Nora の変更は別のブックで行われました。"),
    (
        "The workbook has changed since Nora's change: undo it step by step with Undo.",
        "Nora の変更後にブックが変更されています：元に戻すコマンドで一つずつ取り消してください。",
    ),
    ("Nora|Stop", "停止"),
    ("Stopped.", "停止しました。"),
    ("Nora did not answer in time.", "Nora からの応答が時間内に届きませんでした。"),
    (
        "This tab was in the background: Nora could not act in the workbook.",
        "このタブはバックグラウンドにあったため、Nora はブック内で操作できませんでした。",
    ),
    ("Nora|Resume", "再開"),
    ("Nora|Ask Nora", "Noraに質問"),
    ("Nora|Nora, the Neoffice assistant", "Nora、Neoffice のアシスタント"),
    (
        "Nothing was done in the workbook: Nora could not act in it in time. Ask again if you still need it.",
        "ブック内では何も実行されませんでした：Nora は時間内にブック内で操作できませんでした。まだ必要であれば、もう一度依頼してください。",
    ),
    (
        "Not all of this was done: part of it could not run in the workbook in time.",
        "すべてが実行されたわけではありません：一部はブック内で時間内に実行できませんでした。",
    ),
    ("Nora could not be reached. Check the connection and try again.", "Nora に接続できませんでした。接続を確認して、もう一度お試しください。"),
    ("Your session has expired. Sign in again.", "セッションの有効期限が切れました。もう一度サインインしてください。"),
    (
        "The server could not answer (error {status}). Try again in a moment.",
        "サーバーから応答がありませんでした（エラー {status}）。しばらくしてから再度お試しください。",
    ),
    ("Nora's answer could not be read.", "Nora の回答を読み取れませんでした。"),
    (
        "This workbook is protected by a password: GridCraft can't save it encrypted, so the original stays untouched in the Drive.",
        "このブックはパスワードで保護されています: GridCraft は暗号化した状態で保存できないため、元のファイルは Drive 上でそのまま残ります。",
    ),
    (
        "This workbook is reserved by its author and was opened read-only: GridCraft doesn't save over it, so the original stays untouched in the Drive.",
        "このブックは作成者によって予約されており、読み取り専用で開かれました。GridCraft では上書き保存されないため、元のファイルは Drive 上で変更されずに残ります。",
    ),
    (
        "The browser did not let the editor read the clipboard. Paste with Ctrl+V (⌘V on a Mac).",
        "ブラウザーがエディターによるクリップボードの読み取りを許可しませんでした。Ctrl+V（Macでは⌘V）で貼り付けてください。",
    ),
];

/// The same in Simplified Chinese.
const CHINESE: &[(&str, &str)] = &[
    ("Couldn't save {name}: {error}", "无法保存 {name}：{error}"),
    ("This workbook is opened from the page that hosts the editor.", "此工作簿是从承载编辑器的页面打开的。"),
    ("This workbook is open for reading only: you can't change it.", "此工作簿以只读方式打开：无法对其进行更改。"),
    ("Assistant", "助手"),
    ("Show the Nora assistant pane (experimental)", "显示 Nora 助手窗格（实验性）"),
    ("Nora isn't available in this version yet", "Nora 在此版本中暂不可用"),
    ("New conversation", "新对话"),
    ("Nora|Undo", "撤销"),
    ("Undo the last change Nora made to the workbook", "撤销 Nora 对工作簿所做的最后一次更改"),
    ("Ask Nora…", "向 Nora 提问…"),
    ("Send", "发送"),
    ("Nora is working…", "Nora 正在处理…"),
    ("Nora is thinking…", "Nora 正在思考…"),
    ("Nora is reading the workbook…", "Nora 正在阅读工作簿…"),
    ("Nora is editing the workbook…", "Nora 正在编辑工作簿…"),
    ("Nora is finishing up…", "Nora 即将完成…"),
    ("How can I help?", "我能帮您做什么？"),
    ("Undo this change", "撤销此更改"),
    ("Summarise this workbook", "总结此工作簿"),
    ("Explain the formulas", "解释公式"),
    ("Check the figures for errors", "检查工作簿中的数字是否有误"),
    ("File it with a customer or a project", "归档到客户或项目"),
    ("Dictate", "听写"),
    ("Stop and keep what you said", "停止并保留已说内容"),
    ("Writing down what you said…", "正在记录您所说的内容…"),
    ("I did not hear anything. Try again, a little closer to the microphone.", "没有听到声音。请再试一次，并靠近麦克风一些。"),
    ("The microphone is blocked. Allow it for this page, then try again.", "麦克风已被阻止。请为此页面允许使用麦克风，然后重试。"),
    ("No microphone found on this computer.", "此计算机未找到麦克风。"),
    ("The dictation did not work. Try again, or type your request.", "听写未成功。请重试，或输入您的请求。"),
    ("Nora|Cancel", "取消"),
    ("Ask Nora to fill in, calculate, sort or format your workbook.", "让 Nora 填充、计算、排序或设置工作簿的格式。"),
    ("Nora wants to:", "Nora 想要执行："),
    ("Nora|Allow", "允许"),
    ("Refuse", "拒绝"),
    ("Read the workbook", "读取工作簿"),
    ("Run {command}", "执行 {command}"),
    ("Run {count} commands", "执行 {count} 个命令"),
    ("Select \"{text}\"", "选择“{text}”"),
    ("Type \"{text}\"", "输入“{text}”"),
    ("Look at page {page}", "查看第 {page} 页"),
    ("Save the workbook", "保存工作簿"),
    ("Undo the last change", "撤销上一次更改"),
    ("There is nothing of Nora's to undo.", "没有可以撤销的 Nora 更改。"),
    ("Nora's change was made in another workbook.", "Nora 的更改是在另一个工作簿中进行的。"),
    ("The workbook has changed since Nora's change: undo it step by step with Undo.", "Nora 更改后工作簿已发生变化：请使用“撤销”命令逐步撤销。"),
    ("Nora|Stop", "停止"),
    ("Stopped.", "已停止。"),
    ("Nora did not answer in time.", "Nora 未能及时回复。"),
    ("This tab was in the background: Nora could not act in the workbook.", "该标签页处于后台：Nora 无法在工作簿中执行操作。"),
    ("Nora|Resume", "恢复"),
    ("Nora|Ask Nora", "询问 Nora"),
    ("Nora|Nora, the Neoffice assistant", "Nora，Neoffice 助手"),
    (
        "Nothing was done in the workbook: Nora could not act in it in time. Ask again if you still need it.",
        "工作簿中没有做任何更改：Nora 未能及时在其中执行操作。如果仍需要，请再次提出请求。",
    ),
    ("Not all of this was done: part of it could not run in the workbook in time.", "并非全部都已完成：其中一部分未能及时在工作簿中运行。"),
    ("Nora could not be reached. Check the connection and try again.", "无法连接到 Nora。请检查网络连接后重试。"),
    ("Your session has expired. Sign in again.", "您的会话已过期，请重新登录。"),
    ("The server could not answer (error {status}). Try again in a moment.", "服务器无法响应（错误 {status}）。请稍后重试。"),
    ("Nora's answer could not be read.", "无法读取 Nora 的回复。"),
    (
        "This workbook is protected by a password: GridCraft can't save it encrypted, so the original stays untouched in the Drive.",
        "此工作簿受密码保护：GridCraft 无法以加密方式保存，因此 Drive 中的原始文件保持不变。",
    ),
    (
        "This workbook is reserved by its author and was opened read-only: GridCraft doesn't save over it, so the original stays untouched in the Drive.",
        "此工作簿已被其作者保留，并以只读方式打开：GridCraft 不会覆盖保存，因此原件在 Drive 中保持不变。",
    ),
    (
        "The browser did not let the editor read the clipboard. Paste with Ctrl+V (⌘V on a Mac).",
        "浏览器未允许编辑器读取剪贴板。请使用 Ctrl+V（Mac 上为 ⌘V）粘贴。",
    ),
];

/// The same in Korean.
const KOREAN: &[(&str, &str)] = &[
    ("Couldn't save {name}: {error}", "{name}을(를) 저장할 수 없습니다: {error}"),
    ("This workbook is opened from the page that hosts the editor.", "이 통합 문서는 편집기가 포함된 페이지에서 열려 있습니다."),
    ("This workbook is open for reading only: you can't change it.", "이 통합 문서는 읽기 전용으로 열려 있어 변경할 수 없습니다."),
    ("Assistant", "어시스턴트"),
    ("Show the Nora assistant pane (experimental)", "Nora 어시스턴트 패널 표시 (실험적)"),
    ("Nora isn't available in this version yet", "Nora는 이 버전에서 아직 사용할 수 없습니다"),
    ("New conversation", "새 대화"),
    ("Nora|Undo", "실행 취소"),
    ("Undo the last change Nora made to the workbook", "Nora가 통합 문서에 적용한 마지막 변경을 실행 취소"),
    ("Ask Nora…", "Nora에게 질문…"),
    ("Send", "보내기"),
    ("Nora is working…", "Nora가 작업 중…"),
    ("Nora is thinking…", "Nora가 생각하는 중…"),
    ("Nora is reading the workbook…", "Nora가 통합 문서를 읽는 중…"),
    ("Nora is editing the workbook…", "Nora가 통합 문서를 편집하는 중…"),
    ("Nora is finishing up…", "Nora가 마무리하는 중…"),
    ("How can I help?", "무엇을 도와드릴까요?"),
    ("Undo this change", "이 변경 사항 실행 취소"),
    ("Summarise this workbook", "이 통합 문서 요약"),
    ("Explain the formulas", "수식 설명"),
    ("Check the figures for errors", "통합 문서의 숫자에 오류가 있는지 확인"),
    ("File it with a customer or a project", "고객 또는 프로젝트에 분류"),
    ("Dictate", "받아쓰기"),
    ("Stop and keep what you said", "중지하고 말한 내용 유지"),
    ("Writing down what you said…", "말씀하신 내용을 받아 적는 중…"),
    (
        "I did not hear anything. Try again, a little closer to the microphone.",
        "아무 소리도 들리지 않았습니다. 마이크에 조금 더 가까이 대고 다시 시도해 주세요.",
    ),
    (
        "The microphone is blocked. Allow it for this page, then try again.",
        "마이크가 차단되었습니다. 이 페이지에 마이크 사용을 허용한 후 다시 시도해 주세요.",
    ),
    ("No microphone found on this computer.", "이 컴퓨터에서 마이크를 찾을 수 없습니다."),
    ("The dictation did not work. Try again, or type your request.", "받아쓰기가 작동하지 않았습니다. 다시 시도하거나 요청을 입력해 주세요."),
    ("Nora|Cancel", "취소"),
    ("Ask Nora to fill in, calculate, sort or format your workbook.", "Nora에게 통합 문서 채우기, 계산, 정렬 또는 서식 지정을 요청하세요."),
    ("Nora wants to:", "Nora가 다음을 하려고 합니다:"),
    ("Nora|Allow", "허용"),
    ("Refuse", "거부"),
    ("Read the workbook", "통합 문서 읽기"),
    ("Run {command}", "{command} 실행"),
    ("Run {count} commands", "{count}개 명령 실행"),
    ("Select \"{text}\"", "“{text}” 선택"),
    ("Type \"{text}\"", "“{text}” 입력"),
    ("Look at page {page}", "{page} 페이지 보기"),
    ("Save the workbook", "통합 문서 저장"),
    ("Undo the last change", "마지막 변경 실행 취소"),
    ("There is nothing of Nora's to undo.", "실행 취소할 Nora의 변경 사항이 없습니다."),
    ("Nora's change was made in another workbook.", "Nora의 변경 사항은 다른 통합 문서에서 이루어졌습니다."),
    (
        "The workbook has changed since Nora's change: undo it step by step with Undo.",
        "Nora의 변경 이후 통합 문서가 변경되었습니다: 실행 취소 명령으로 한 단계씩 되돌리세요.",
    ),
    ("Nora|Stop", "중지"),
    ("Stopped.", "중지되었습니다."),
    ("Nora did not answer in time.", "Nora가 제시간에 응답하지 않았습니다."),
    ("This tab was in the background: Nora could not act in the workbook.", "이 탭이 백그라운드에 있어서 Nora가 통합 문서에서 작업할 수 없었습니다."),
    ("Nora|Resume", "다시 시작"),
    ("Nora|Ask Nora", "Nora에게 문의"),
    ("Nora|Nora, the Neoffice assistant", "Nora, Neoffice 어시스턴트"),
    (
        "Nothing was done in the workbook: Nora could not act in it in time. Ask again if you still need it.",
        "통합 문서에서 아무 작업도 처리되지 않았습니다: Nora가 제때 통합 문서에서 작업할 수 없었습니다. 여전히 필요하면 다시 요청해 주세요.",
    ),
    (
        "Not all of this was done: part of it could not run in the workbook in time.",
        "모든 작업이 완료된 것은 아닙니다: 일부 작업을 제때 통합 문서에서 실행할 수 없었습니다.",
    ),
    ("Nora could not be reached. Check the connection and try again.", "Nora에 연결할 수 없습니다. 연결 상태를 확인하고 다시 시도해 주세요."),
    ("Your session has expired. Sign in again.", "세션이 만료되었습니다. 다시 로그인해 주세요."),
    (
        "The server could not answer (error {status}). Try again in a moment.",
        "서버가 응답하지 못했습니다(오류 {status}). 잠시 후 다시 시도해 주세요.",
    ),
    ("Nora's answer could not be read.", "Nora의 응답을 읽을 수 없습니다."),
    (
        "This workbook is protected by a password: GridCraft can't save it encrypted, so the original stays untouched in the Drive.",
        "이 통합 문서는 암호로 보호되어 있습니다: GridCraft는 암호화된 상태로 저장할 수 없으므로 Drive의 원본은 그대로 유지됩니다.",
    ),
    (
        "This workbook is reserved by its author and was opened read-only: GridCraft doesn't save over it, so the original stays untouched in the Drive.",
        "이 통합 문서는 작성자가 예약했으며 읽기 전용으로 열렸습니다. GridCraft는 이를 덮어쓰지 않으므로 원본은 Drive에 그대로 남아 있습니다.",
    ),
    (
        "The browser did not let the editor read the clipboard. Paste with Ctrl+V (⌘V on a Mac).",
        "브라우저가 편집기의 클립보드 읽기를 허용하지 않았습니다. Ctrl+V(Mac에서는 ⌘V)로 붙여넣으세요.",
    ),
];

/// The same in Serbian (Latin script, ekavian, as upstream's `sr.rs`).
const SERBIAN: &[(&str, &str)] = &[
    ("Couldn't save {name}: {error}", "Nije moguće sačuvati {name}: {error}"),
    ("This workbook is opened from the page that hosts the editor.", "Ova radna sveska je otvorena sa stranice na kojoj se nalazi uređivač."),
    ("This workbook is open for reading only: you can't change it.", "Ова радна свеска је отворена само за читање: не можете је мењати."),
    ("Assistant", "Asistent"),
    ("Show the Nora assistant pane (experimental)", "Prikaži okno asistenta Nora (eksperimentalno)"),
    ("Nora isn't available in this version yet", "Nora još nije dostupna u ovoj verziji"),
    ("New conversation", "Novi razgovor"),
    ("Nora|Undo", "Opozovi"),
    ("Undo the last change Nora made to the workbook", "Opozovi poslednju izmenu koju je Nora napravila u radnoj svesci"),
    ("Ask Nora…", "Pitaj Noru…"),
    ("Send", "Pošalji"),
    ("Nora is working…", "Nora radi…"),
    ("Nora is thinking…", "Nora razmišlja…"),
    ("Nora is reading the workbook…", "Nora čita radnu svesku…"),
    ("Nora is editing the workbook…", "Nora uređuje radnu svesku…"),
    ("Nora is finishing up…", "Nora završava…"),
    ("How can I help?", "Kako mogu da pomognem?"),
    ("Undo this change", "Opozovi ovu izmenu"),
    ("Summarise this workbook", "Sažmi ovu radnu svesku"),
    ("Explain the formulas", "Objasni formule"),
    ("Check the figures for errors", "Proveri da li ima grešaka u brojevima"),
    ("File it with a customer or a project", "Разврстај код клијента или на пројекат"),
    ("Dictate", "Diktiraj"),
    ("Stop and keep what you said", "Zaustavi i zadrži ono što ste rekli"),
    ("Writing down what you said…", "Nora zapisuje ono što ste rekli…"),
    ("I did not hear anything. Try again, a little closer to the microphone.", "Nije se ništa čulo. Pokušajte ponovo, malo bliže mikrofonu."),
    (
        "The microphone is blocked. Allow it for this page, then try again.",
        "Mikrofon je blokiran. Dozvolite pristup za ovu stranicu, pa pokušajte ponovo.",
    ),
    ("No microphone found on this computer.", "Na ovom računaru nije pronađen mikrofon."),
    ("The dictation did not work. Try again, or type your request.", "Diktiranje nije uspelo. Pokušajte ponovo ili ukucajte zahtev."),
    ("Nora|Cancel", "Otkaži"),
    ("Ask Nora to fill in, calculate, sort or format your workbook.", "Zamoli Noru da popuni, izračuna, sortira ili oblikuje radnu svesku."),
    ("Nora wants to:", "Nora želi da:"),
    ("Nora|Allow", "Dozvoli"),
    ("Refuse", "Odbij"),
    ("Read the workbook", "Pročitaj radnu svesku"),
    ("Run {command}", "Pokreni {command}"),
    ("Run {count} commands", "Pokreni {count} komandi"),
    ("Select \"{text}\"", "Izaberi \"{text}\""),
    ("Type \"{text}\"", "Unesi \"{text}\""),
    ("Look at page {page}", "Pogledaj stranicu {page}"),
    ("Save the workbook", "Sačuvaj radnu svesku"),
    ("Undo the last change", "Opozovi poslednju izmenu"),
    ("There is nothing of Nora's to undo.", "Nema nijedne Norine izmene za opozivanje."),
    ("Nora's change was made in another workbook.", "Norina izmena je napravljena u drugoj radnoj svesci."),
    (
        "The workbook has changed since Nora's change: undo it step by step with Undo.",
        "Radna sveska se promenila posle Norine izmene: opozovi je korak po korak pomoću komande Opozovi.",
    ),
    ("Nora|Stop", "Zaustavi"),
    ("Stopped.", "Zaustavljeno."),
    ("Nora did not answer in time.", "Nora nije odgovorila na vreme."),
    ("This tab was in the background: Nora could not act in the workbook.", "Ovaj tab je bio u pozadini: Nora nije mogla da deluje u radnoj svesci."),
    ("Nora|Resume", "Nastavi"),
    ("Nora|Ask Nora", "Pitajte Noru"),
    ("Nora|Nora, the Neoffice assistant", "Nora, asistentkinja Neoffice"),
    (
        "Nothing was done in the workbook: Nora could not act in it in time. Ask again if you still need it.",
        "Ništa nije urađeno u radnoj svesci: Nora nije na vreme mogla da deluje u njoj. Ponovo zatražite ako vam je još potrebno.",
    ),
    (
        "Not all of this was done: part of it could not run in the workbook in time.",
        "Nije sve urađeno: deo nije mogao da se izvrši u radnoj svesci na vreme.",
    ),
    ("Nora could not be reached. Check the connection and try again.", "Nije moguće stupiti u vezu sa Norom. Proveri vezu i pokušaj ponovo."),
    ("Your session has expired. Sign in again.", "Sesija je istekla. Prijavi se ponovo."),
    (
        "The server could not answer (error {status}). Try again in a moment.",
        "Server nije mogao da odgovori (greška {status}). Pokušaj ponovo za trenutak.",
    ),
    ("Nora's answer could not be read.", "Norin odgovor nije bilo moguće pročitati."),
    (
        "This workbook is protected by a password: GridCraft can't save it encrypted, so the original stays untouched in the Drive.",
        "Ova radna sveska je zaštićena lozinkom: GridCraft je ne može sačuvati šifrovanu, pa original na Drive ostaje netaknut.",
    ),
    (
        "This workbook is reserved by its author and was opened read-only: GridCraft doesn't save over it, so the original stays untouched in the Drive.",
        "Ову радну свеску је резервисао њен аутор и отворена је само за читање: GridCraft је не преписује, па оригинал остаје нетакнут у Drive-у.",
    ),
    (
        "The browser did not let the editor read the clipboard. Paste with Ctrl+V (⌘V on a Mac).",
        "Прегледач није дозволио уређивачу да чита клипборд. Налепите помоћу Ctrl+V (⌘V на Mac-у).",
    ),
];

/// The same in Greek.
const GREEK: &[(&str, &str)] = &[
    ("Couldn't save {name}: {error}", "Αδυναμία αποθήκευσης του {name}: {error}"),
    ("This workbook is opened from the page that hosts the editor.", "Αυτό το βιβλίο εργασίας ανοίγει από τη σελίδα που φιλοξενεί τον επεξεργαστή."),
    (
        "This workbook is open for reading only: you can't change it.",
        "Αυτό το βιβλίο εργασίας είναι ανοιχτό μόνο για ανάγνωση: δεν μπορείτε να το αλλάξετε.",
    ),
    ("Assistant", "Βοηθός"),
    ("Show the Nora assistant pane (experimental)", "Εμφάνιση του πλαισίου βοηθού Nora (πειραματικό)"),
    ("Nora isn't available in this version yet", "Η Nora δεν είναι ακόμη διαθέσιμη σε αυτή την έκδοση"),
    ("New conversation", "Νέα συνομιλία"),
    ("Nora|Undo", "Αναίρεση"),
    ("Undo the last change Nora made to the workbook", "Αναίρεση της τελευταίας αλλαγής που έκανε η Nora στο βιβλίο εργασίας"),
    ("Ask Nora…", "Ρωτήστε τη Nora…"),
    ("Send", "Αποστολή"),
    ("Nora is working…", "Η Nora εργάζεται…"),
    ("Nora is thinking…", "Η Nora σκέφτεται…"),
    ("Nora is reading the workbook…", "Η Nora διαβάζει το βιβλίο εργασίας…"),
    ("Nora is editing the workbook…", "Η Nora επεξεργάζεται το βιβλίο εργασίας…"),
    ("Nora is finishing up…", "Η Nora ολοκληρώνει…"),
    ("How can I help?", "Πώς μπορώ να βοηθήσω;"),
    ("Undo this change", "Αναίρεση αυτής της αλλαγής"),
    ("Summarise this workbook", "Σύνοψη αυτού του βιβλίου εργασίας"),
    ("Explain the formulas", "Εξήγηση των τύπων"),
    ("Check the figures for errors", "Έλεγχος των αριθμών για λάθη"),
    ("File it with a customer or a project", "Ταξινόμηση σε πελάτη ή σε έργο"),
    ("Dictate", "Υπαγόρευση"),
    ("Stop and keep what you said", "Διακοπή και διατήρηση όσων είπατε"),
    ("Writing down what you said…", "Καταγραφή όσων είπατε…"),
    ("I did not hear anything. Try again, a little closer to the microphone.", "Δεν ακούστηκε τίποτα. Δοκιμάστε ξανά, λίγο πιο κοντά στο μικρόφωνο."),
    (
        "The microphone is blocked. Allow it for this page, then try again.",
        "Το μικρόφωνο είναι αποκλεισμένο. Επιτρέψτε την πρόσβαση για αυτή τη σελίδα και δοκιμάστε ξανά.",
    ),
    ("No microphone found on this computer.", "Δεν βρέθηκε μικρόφωνο σε αυτόν τον υπολογιστή."),
    ("The dictation did not work. Try again, or type your request.", "Η υπαγόρευση δεν λειτούργησε. Δοκιμάστε ξανά ή πληκτρολογήστε το αίτημά σας."),
    ("Nora|Cancel", "Ακύρωση"),
    (
        "Ask Nora to fill in, calculate, sort or format your workbook.",
        "Ζητήστε από τη Nora να συμπληρώσει, να υπολογίσει, να ταξινομήσει ή να μορφοποιήσει το βιβλίο εργασίας σας.",
    ),
    ("Nora wants to:", "Η Nora θέλει να:"),
    ("Nora|Allow", "Αποδοχή"),
    ("Refuse", "Άρνηση"),
    ("Read the workbook", "Ανάγνωση του βιβλίου εργασίας"),
    ("Run {command}", "Εκτέλεση {command}"),
    ("Run {count} commands", "Εκτέλεση {count} εντολών"),
    ("Select \"{text}\"", "Επιλογή \"{text}\""),
    ("Type \"{text}\"", "Πληκτρολόγηση \"{text}\""),
    ("Look at page {page}", "Προβολή της σελίδας {page}"),
    ("Save the workbook", "Αποθήκευση του βιβλίου εργασίας"),
    ("Undo the last change", "Αναίρεση της τελευταίας αλλαγής"),
    ("There is nothing of Nora's to undo.", "Δεν υπάρχει αλλαγή της Nora για αναίρεση."),
    ("Nora's change was made in another workbook.", "Η αλλαγή της Nora έγινε σε άλλο βιβλίο εργασίας."),
    (
        "The workbook has changed since Nora's change: undo it step by step with Undo.",
        "Το βιβλίο εργασίας έχει αλλάξει από την αλλαγή της Nora: αναιρέστε την βήμα βήμα με την εντολή Αναίρεση.",
    ),
    ("Nora|Stop", "Διακοπή"),
    ("Stopped.", "Διακόπηκε."),
    ("Nora did not answer in time.", "Η Nora δεν απάντησε εγκαίρως."),
    (
        "This tab was in the background: Nora could not act in the workbook.",
        "Αυτή η καρτέλα ήταν στο παρασκήνιο: η Nora δεν μπόρεσε να ενεργήσει στο βιβλίο εργασίας.",
    ),
    ("Nora|Resume", "Επανάληψη"),
    ("Nora|Ask Nora", "Ρωτήστε τη Nora"),
    ("Nora|Nora, the Neoffice assistant", "Nora, η βοηθός του Neoffice"),
    (
        "Nothing was done in the workbook: Nora could not act in it in time. Ask again if you still need it.",
        "Δεν έγινε τίποτα στο βιβλίο εργασίας: η Nora δεν μπόρεσε να ενεργήσει σε αυτό εγκαίρως. Ζητήστε ξανά, αν το χρειάζεστε ακόμη.",
    ),
    (
        "Not all of this was done: part of it could not run in the workbook in time.",
        "Δεν ολοκληρώθηκαν όλα: ένα μέρος δεν μπόρεσε να εκτελεστεί στο βιβλίο εργασίας εγκαίρως.",
    ),
    (
        "Nora could not be reached. Check the connection and try again.",
        "Δεν ήταν δυνατή η σύνδεση με τη Nora. Ελέγξτε τη σύνδεση και δοκιμάστε ξανά.",
    ),
    ("Your session has expired. Sign in again.", "Η συνεδρία σας έληξε. Συνδεθείτε ξανά."),
    (
        "The server could not answer (error {status}). Try again in a moment.",
        "Ο διακομιστής δεν μπόρεσε να απαντήσει (σφάλμα {status}). Δοκιμάστε ξανά σε λίγο.",
    ),
    ("Nora's answer could not be read.", "Δεν ήταν δυνατή η ανάγνωση της απάντησης της Nora."),
    (
        "This workbook is protected by a password: GridCraft can't save it encrypted, so the original stays untouched in the Drive.",
        "Αυτό το βιβλίο εργασίας προστατεύεται με κωδικό πρόσβασης: το GridCraft δεν μπορεί να το αποθηκεύσει κρυπτογραφημένο, οπότε το πρωτότυπο παραμένει αμετάβλητο στο Drive.",
    ),
    (
        "This workbook is reserved by its author and was opened read-only: GridCraft doesn't save over it, so the original stays untouched in the Drive.",
        "Αυτό το βιβλίο εργασίας έχει δεσμευτεί από τον δημιουργό του και άνοιξε μόνο για ανάγνωση: το GridCraft δεν το αποθηκεύει από πάνω, οπότε το πρωτότυπο παραμένει ανέπαφο στο Drive.",
    ),
    (
        "The browser did not let the editor read the clipboard. Paste with Ctrl+V (⌘V on a Mac).",
        "Το πρόγραμμα περιήγησης δεν επέτρεψε στον επεξεργαστή να διαβάσει το πρόχειρο. Επικολλήστε με Ctrl+V (⌘V σε Mac).",
    ),
];

/// The same in Turkish.
const TURKISH: &[(&str, &str)] = &[
    ("Couldn't save {name}: {error}", "{name} kaydedilemedi: {error}"),
    ("This workbook is opened from the page that hosts the editor.", "Bu çalışma kitabı, düzenleyiciyi barındıran sayfadan açılıyor."),
    ("This workbook is open for reading only: you can't change it.", "Bu çalışma kitabı yalnızca okuma amacıyla açık: değiştiremezsiniz."),
    ("Assistant", "Asistan"),
    ("Show the Nora assistant pane (experimental)", "Nora asistan panelini göster (deneysel)"),
    ("Nora isn't available in this version yet", "Nora bu sürümde henüz kullanılamıyor"),
    ("New conversation", "Yeni görüşme"),
    ("Nora|Undo", "Geri al"),
    ("Undo the last change Nora made to the workbook", "Nora'nın çalışma kitabında yaptığı son değişikliği geri al"),
    ("Ask Nora…", "Nora'ya sorun…"),
    ("Send", "Gönder"),
    ("Nora is working…", "Nora çalışıyor…"),
    ("Nora is thinking…", "Nora düşünüyor…"),
    ("Nora is reading the workbook…", "Nora çalışma kitabını okuyor…"),
    ("Nora is editing the workbook…", "Nora çalışma kitabını düzenliyor…"),
    ("Nora is finishing up…", "Nora işini bitiriyor…"),
    ("How can I help?", "Size nasıl yardımcı olabilirim?"),
    ("Undo this change", "Bu değişikliği geri al"),
    ("Summarise this workbook", "Bu çalışma kitabını özetle"),
    ("Explain the formulas", "Formülleri açıkla"),
    ("Check the figures for errors", "Rakamları hatalara karşı kontrol et"),
    ("File it with a customer or a project", "Müşteriye veya projeye kaydet"),
    ("Dictate", "Diktele"),
    ("Stop and keep what you said", "Durdur ve söylediklerini tut"),
    ("Writing down what you said…", "Söylediklerinizi yazıya döküyor…"),
    (
        "I did not hear anything. Try again, a little closer to the microphone.",
        "Hiçbir ses duyulmadı. Mikrofona biraz daha yaklaşarak tekrar deneyin.",
    ),
    ("The microphone is blocked. Allow it for this page, then try again.", "Mikrofon engellenmiş. Bu sayfa için izin verin ve tekrar deneyin."),
    ("No microphone found on this computer.", "Bu bilgisayarda mikrofon bulunamadı."),
    ("The dictation did not work. Try again, or type your request.", "Diktelemek işe yaramadı. Tekrar deneyin ya da isteğinizi yazın."),
    ("Nora|Cancel", "İptal"),
    (
        "Ask Nora to fill in, calculate, sort or format your workbook.",
        "Nora'dan çalışma kitabınızı doldurmasını, hesaplamasını, sıralamasını veya biçimlendirmesini isteyin.",
    ),
    ("Nora wants to:", "Nora şunu yapmak istiyor:"),
    ("Nora|Allow", "İzin ver"),
    ("Refuse", "Reddet"),
    ("Read the workbook", "Çalışma kitabını oku"),
    ("Run {command}", "{command} çalıştır"),
    ("Run {count} commands", "{count} komut çalıştır"),
    ("Select \"{text}\"", "\"{text}\" seç"),
    ("Type \"{text}\"", "\"{text}\" yaz"),
    ("Look at page {page}", "{page} sayfasına bak"),
    ("Save the workbook", "Çalışma kitabını kaydet"),
    ("Undo the last change", "Son değişikliği geri al"),
    ("There is nothing of Nora's to undo.", "Geri alınacak Nora değişikliği yok."),
    ("Nora's change was made in another workbook.", "Nora'nın değişikliği başka bir çalışma kitabında yapıldı."),
    (
        "The workbook has changed since Nora's change: undo it step by step with Undo.",
        "Nora'nın değişikliğinden sonra çalışma kitabı değişti: Geri al komutuyla adım adım geri alın.",
    ),
    ("Nora|Stop", "Durdur"),
    ("Stopped.", "Durduruldu."),
    ("Nora did not answer in time.", "Nora zamanında yanıt vermedi."),
    ("This tab was in the background: Nora could not act in the workbook.", "Bu sekme arka plandaydı: Nora çalışma kitabında işlem yapamadı."),
    ("Nora|Resume", "Devam et"),
    ("Nora|Ask Nora", "Nora'ya sorun"),
    ("Nora|Nora, the Neoffice assistant", "Nora, Neoffice asistanı"),
    (
        "Nothing was done in the workbook: Nora could not act in it in time. Ask again if you still need it.",
        "Çalışma kitabında hiçbir şey yapılmadı: Nora zamanında çalışma kitabında işlem yapamadı. Hâlâ gerekiyorsa lütfen yeniden isteyin.",
    ),
    (
        "Not all of this was done: part of it could not run in the workbook in time.",
        "Bunların hepsi yapılmadı: bir kısmı zamanında çalışma kitabında çalıştırılamadı.",
    ),
    ("Nora could not be reached. Check the connection and try again.", "Nora'ya ulaşılamadı. Bağlantıyı kontrol edip yeniden deneyin."),
    ("Your session has expired. Sign in again.", "Oturumunuzun süresi doldu. Yeniden oturum açın."),
    ("The server could not answer (error {status}). Try again in a moment.", "Sunucu yanıt veremedi (hata {status}). Birazdan yeniden deneyin."),
    ("Nora's answer could not be read.", "Nora'nın yanıtı okunamadı."),
    (
        "This workbook is protected by a password: GridCraft can't save it encrypted, so the original stays untouched in the Drive.",
        "Bu çalışma kitabı bir parolayla korunuyor: GridCraft onu şifreli olarak kaydedemez, bu yüzden özgün dosya Drive'da olduğu gibi kalır.",
    ),
    (
        "This workbook is reserved by its author and was opened read-only: GridCraft doesn't save over it, so the original stays untouched in the Drive.",
        "Bu çalışma kitabı yazarı tarafından ayrılmış ve salt okunur olarak açıldı: GridCraft üzerine yazmaz, bu yüzden özgün dosya Drive'da değişmeden kalır.",
    ),
    (
        "The browser did not let the editor read the clipboard. Paste with Ctrl+V (⌘V on a Mac).",
        "Tarayıcı, düzenleyicinin panoyu okumasına izin vermedi. Ctrl+V (Mac'te ⌘V) ile yapıştırın.",
    ),
];

/// The same in Polish.
const POLISH: &[(&str, &str)] = &[
    ("Couldn't save {name}: {error}", "Nie udało się zapisać {name}: {error}"),
    ("This workbook is opened from the page that hosts the editor.", "Ten skoroszyt jest otwierany ze strony, na której znajduje się edytor."),
    ("This workbook is open for reading only: you can't change it.", "Ten skoroszyt jest otwarty tylko do odczytu: nie można go zmienić."),
    ("Assistant", "Asystent"),
    ("Show the Nora assistant pane (experimental)", "Pokaż panel asystenta Nora (eksperymentalne)"),
    ("Nora isn't available in this version yet", "Nora nie jest jeszcze dostępna w tej wersji"),
    ("New conversation", "Nowa rozmowa"),
    ("Nora|Undo", "Cofnij"),
    ("Undo the last change Nora made to the workbook", "Cofnij ostatnią zmianę, jaką Nora wprowadziła w skoroszycie"),
    ("Ask Nora…", "Zapytaj Norę…"),
    ("Send", "Wyślij"),
    ("Nora is working…", "Nora pracuje…"),
    ("Nora is thinking…", "Nora myśli…"),
    ("Nora is reading the workbook…", "Nora czyta skoroszyt…"),
    ("Nora is editing the workbook…", "Nora edytuje skoroszyt…"),
    ("Nora is finishing up…", "Nora kończy…"),
    ("How can I help?", "W czym mogę pomóc?"),
    ("Undo this change", "Cofnij tę zmianę"),
    ("Summarise this workbook", "Podsumuj ten skoroszyt"),
    ("Explain the formulas", "Wyjaśnij formuły"),
    ("Check the figures for errors", "Sprawdź liczby pod kątem błędów"),
    ("File it with a customer or a project", "Przypisz do klienta lub projektu"),
    ("Dictate", "Dyktuj"),
    ("Stop and keep what you said", "Zatrzymaj i zachowaj dyktowany tekst"),
    ("Writing down what you said…", "Zapisywanie tego, co powiedziano…"),
    (
        "I did not hear anything. Try again, a little closer to the microphone.",
        "Nic nie usłyszano. Spróbuj ponownie, mówiąc trochę bliżej mikrofonu.",
    ),
    (
        "The microphone is blocked. Allow it for this page, then try again.",
        "Mikrofon jest zablokowany. Zezwól na dostęp dla tej strony i spróbuj ponownie.",
    ),
    ("No microphone found on this computer.", "Nie znaleziono mikrofonu na tym komputerze."),
    ("The dictation did not work. Try again, or type your request.", "Dyktowanie nie działa. Spróbuj ponownie lub wpisz swoją prośbę."),
    ("Nora|Cancel", "Anuluj"),
    (
        "Ask Nora to fill in, calculate, sort or format your workbook.",
        "Poproś Norę, aby wypełniła, obliczyła, posortowała lub sformatowała Twój skoroszyt.",
    ),
    ("Nora wants to:", "Nora chce:"),
    ("Nora|Allow", "Zezwól"),
    ("Refuse", "Odrzuć"),
    ("Read the workbook", "Odczytaj skoroszyt"),
    ("Run {command}", "Uruchom {command}"),
    ("Run {count} commands", "Uruchom {count} poleceń"),
    ("Select \"{text}\"", "Zaznacz \"{text}\""),
    ("Type \"{text}\"", "Wpisz \"{text}\""),
    ("Look at page {page}", "Zobacz stronę {page}"),
    ("Save the workbook", "Zapisz skoroszyt"),
    ("Undo the last change", "Cofnij ostatnią zmianę"),
    ("There is nothing of Nora's to undo.", "Nie ma żadnej zmiany Nory do cofnięcia."),
    ("Nora's change was made in another workbook.", "Zmiana Nory została wprowadzona w innym skoroszycie."),
    (
        "The workbook has changed since Nora's change: undo it step by step with Undo.",
        "Skoroszyt zmienił się od zmiany Nory: cofnij ją krok po kroku poleceniem Cofnij.",
    ),
    ("Nora|Stop", "Zatrzymaj"),
    ("Stopped.", "Zatrzymano."),
    ("Nora did not answer in time.", "Nora nie odpowiedziała na czas."),
    ("This tab was in the background: Nora could not act in the workbook.", "Ta karta była w tle: Nora nie mogła wykonać działania w skoroszycie."),
    ("Nora|Resume", "Wznów"),
    ("Nora|Ask Nora", "Zapytaj Norę"),
    ("Nora|Nora, the Neoffice assistant", "Nora, asystentka Neoffice"),
    (
        "Nothing was done in the workbook: Nora could not act in it in time. Ask again if you still need it.",
        "Nic nie zostało zrobione w skoroszycie: Nora nie zdążyła w nim zadziałać. Jeśli nadal jest to potrzebne, zleć to ponownie.",
    ),
    (
        "Not all of this was done: part of it could not run in the workbook in time.",
        "Nie wszystko zostało wykonane: część nie mogła zostać uruchomiona w skoroszycie na czas.",
    ),
    ("Nora could not be reached. Check the connection and try again.", "Nie udało się połączyć z Norą. Sprawdź połączenie i spróbuj ponownie."),
    ("Your session has expired. Sign in again.", "Twoja sesja wygasła. Zaloguj się ponownie."),
    (
        "The server could not answer (error {status}). Try again in a moment.",
        "Serwer nie mógł odpowiedzieć (błąd {status}). Spróbuj ponownie za chwilę.",
    ),
    ("Nora's answer could not be read.", "Nie udało się odczytać odpowiedzi Nory."),
    (
        "This workbook is protected by a password: GridCraft can't save it encrypted, so the original stays untouched in the Drive.",
        "Ten skoroszyt jest chroniony hasłem: GridCraft nie może zapisać go zaszyfrowanego, więc oryginał pozostaje nietknięty w Drive.",
    ),
    (
        "This workbook is reserved by its author and was opened read-only: GridCraft doesn't save over it, so the original stays untouched in the Drive.",
        "Ten skoroszyt jest zarezerwowany przez autora i otwarto go tylko do odczytu: GridCraft nie nadpisuje go, więc oryginał pozostaje nietknięty w Drive.",
    ),
    (
        "The browser did not let the editor read the clipboard. Paste with Ctrl+V (⌘V on a Mac).",
        "Przeglądarka nie pozwoliła edytorowi odczytać schowka. Wklej, używając Ctrl+V (⌘V na Macu).",
    ),
];

/// The same in Italian.
const ITALIAN: &[(&str, &str)] = &[
    ("Couldn't save {name}: {error}", "Impossibile salvare {name}: {error}"),
    ("This workbook is opened from the page that hosts the editor.", "Questa cartella di lavoro viene aperta dalla pagina che ospita l'editor."),
    ("This workbook is open for reading only: you can't change it.", "Questa cartella di lavoro è aperta in sola lettura: non può modificarla."),
    ("Assistant", "Assistente"),
    ("Show the Nora assistant pane (experimental)", "Mostra il pannello dell'assistente Nora (sperimentale)"),
    ("Nora isn't available in this version yet", "Nora non è ancora disponibile in questa versione"),
    ("New conversation", "Nuova conversazione"),
    ("Nora|Undo", "Annulla"),
    ("Undo the last change Nora made to the workbook", "Annulla l'ultima modifica apportata da Nora alla cartella di lavoro"),
    ("Ask Nora…", "Chiedi a Nora…"),
    ("Send", "Invia"),
    ("Nora is working…", "Nora sta lavorando…"),
    ("Nora is thinking…", "Nora sta pensando…"),
    ("Nora is reading the workbook…", "Nora sta leggendo la cartella di lavoro…"),
    ("Nora is editing the workbook…", "Nora sta modificando la cartella di lavoro…"),
    ("Nora is finishing up…", "Nora sta concludendo…"),
    ("How can I help?", "Come posso aiutarti?"),
    ("Undo this change", "Annulla questa modifica"),
    ("Summarise this workbook", "Riassumi questa cartella di lavoro"),
    ("Explain the formulas", "Spiega le formule"),
    ("Check the figures for errors", "Controlla i numeri per eventuali errori"),
    ("File it with a customer or a project", "Archivia presso un cliente o in un progetto"),
    ("Dictate", "Detta"),
    ("Stop and keep what you said", "Interrompi e conserva ciò che hai detto"),
    ("Writing down what you said…", "Nora sta trascrivendo ciò che hai detto…"),
    (
        "I did not hear anything. Try again, a little closer to the microphone.",
        "Non ho sentito nulla. Riprova, avvicinandoti un po' di più al microfono.",
    ),
    (
        "The microphone is blocked. Allow it for this page, then try again.",
        "Il microfono è bloccato. Consenti l'accesso per questa pagina, poi riprova.",
    ),
    ("No microphone found on this computer.", "Nessun microfono trovato su questo computer."),
    ("The dictation did not work. Try again, or type your request.", "La dettatura non ha funzionato. Riprova oppure scrivi la tua richiesta."),
    ("Nora|Cancel", "Annulla"),
    (
        "Ask Nora to fill in, calculate, sort or format your workbook.",
        "Chiedi a Nora di compilare, calcolare, ordinare o formattare la tua cartella di lavoro.",
    ),
    ("Nora wants to:", "Nora vuole:"),
    ("Nora|Allow", "Consenti"),
    ("Refuse", "Rifiuta"),
    ("Read the workbook", "Leggi la cartella di lavoro"),
    ("Run {command}", "Esegui {command}"),
    ("Run {count} commands", "Esegui {count} comandi"),
    ("Select \"{text}\"", "Seleziona \"{text}\""),
    ("Type \"{text}\"", "Digita \"{text}\""),
    ("Look at page {page}", "Consulta la pagina {page}"),
    ("Save the workbook", "Salva la cartella di lavoro"),
    ("Undo the last change", "Annulla l'ultima modifica"),
    ("There is nothing of Nora's to undo.", "Non c'è nessuna modifica di Nora da annullare."),
    ("Nora's change was made in another workbook.", "La modifica di Nora è stata fatta in un'altra cartella di lavoro."),
    (
        "The workbook has changed since Nora's change: undo it step by step with Undo.",
        "La cartella di lavoro è cambiata dopo la modifica di Nora: annullala passo passo con Annulla.",
    ),
    ("Nora|Stop", "Interrompi"),
    ("Stopped.", "Interrotto."),
    ("Nora did not answer in time.", "Nora non ha risposto in tempo."),
    (
        "This tab was in the background: Nora could not act in the workbook.",
        "Questa scheda era in background: Nora non ha potuto agire nella cartella di lavoro.",
    ),
    ("Nora|Resume", "Riprendi"),
    ("Nora|Ask Nora", "Chiedi a Nora"),
    ("Nora|Nora, the Neoffice assistant", "Nora, l'assistente Neoffice"),
    (
        "Nothing was done in the workbook: Nora could not act in it in time. Ask again if you still need it.",
        "Nella cartella di lavoro non è stato fatto nulla: Nora non ha potuto agire in tempo. Riprova se ne hai ancora bisogno.",
    ),
    (
        "Not all of this was done: part of it could not run in the workbook in time.",
        "Non tutto è stato fatto: una parte non ha potuto essere eseguita in tempo nella cartella di lavoro.",
    ),
    ("Nora could not be reached. Check the connection and try again.", "Impossibile raggiungere Nora. Controlla la connessione e riprova."),
    ("Your session has expired. Sign in again.", "La sessione è scaduta. Accedi di nuovo."),
    (
        "The server could not answer (error {status}). Try again in a moment.",
        "Il server non ha potuto rispondere (errore {status}). Riprova tra poco.",
    ),
    ("Nora's answer could not be read.", "Impossibile leggere la risposta di Nora."),
    (
        "This workbook is protected by a password: GridCraft can't save it encrypted, so the original stays untouched in the Drive.",
        "Questa cartella di lavoro è protetta da password: GridCraft non può salvarla cifrata, quindi l'originale resta intatto nel Drive.",
    ),
    (
        "This workbook is reserved by its author and was opened read-only: GridCraft doesn't save over it, so the original stays untouched in the Drive.",
        "Questa cartella di lavoro è riservata dal suo autore ed è stata aperta in sola lettura: GridCraft non la sovrascrive, quindi l'originale resta intatto nel Drive.",
    ),
    (
        "The browser did not let the editor read the clipboard. Paste with Ctrl+V (⌘V on a Mac).",
        "Il browser non ha consentito all'editor di leggere gli appunti. Incolla con Ctrl+V (⌘V su Mac).",
    ),
];

/// The same in Ukrainian.
const UKRAINIAN: &[(&str, &str)] = &[
    ("Couldn't save {name}: {error}", "Не вдалося зберегти {name}: {error}"),
    ("This workbook is opened from the page that hosts the editor.", "Цю книгу відкрито зі сторінки, на якій розміщено редактор."),
    ("This workbook is open for reading only: you can't change it.", "Ця книга відкрита лише для читання: її не можна змінити."),
    ("Assistant", "Помічник"),
    ("Show the Nora assistant pane (experimental)", "Показати панель помічника Nora (експериментально)"),
    ("Nora isn't available in this version yet", "Nora ще недоступна в цій версії"),
    ("New conversation", "Нова розмова"),
    ("Nora|Undo", "Скасувати"),
    ("Undo the last change Nora made to the workbook", "Скасувати останню зміну, внесену Nora до книги"),
    ("Ask Nora…", "Запитайте Nora…"),
    ("Send", "Надіслати"),
    ("Nora is working…", "Nora працює…"),
    ("Nora is thinking…", "Nora думає…"),
    ("Nora is reading the workbook…", "Nora читає книгу…"),
    ("Nora is editing the workbook…", "Nora редагує книгу…"),
    ("Nora is finishing up…", "Nora завершує…"),
    ("How can I help?", "Чим можу допомогти?"),
    ("Undo this change", "Скасувати цю зміну"),
    ("Summarise this workbook", "Підсумувати цю книгу"),
    ("Explain the formulas", "Пояснити формули"),
    ("Check the figures for errors", "Перевірити числа на помилки"),
    ("File it with a customer or a project", "Розмістити в клієнта або в проєкті"),
    ("Dictate", "Диктувати"),
    ("Stop and keep what you said", "Зупинити й зберегти сказане"),
    ("Writing down what you said…", "Nora записує сказане…"),
    ("I did not hear anything. Try again, a little closer to the microphone.", "Нічого не почуто. Спробуйте ще раз, трохи ближче до мікрофона."),
    (
        "The microphone is blocked. Allow it for this page, then try again.",
        "Мікрофон заблоковано. Дозвольте доступ для цієї сторінки й спробуйте ще раз.",
    ),
    ("No microphone found on this computer.", "На цьому комп'ютері мікрофон не знайдено."),
    ("The dictation did not work. Try again, or type your request.", "Диктування не спрацювало. Спробуйте ще раз або введіть запит."),
    ("Nora|Cancel", "Скасувати"),
    (
        "Ask Nora to fill in, calculate, sort or format your workbook.",
        "Попросіть Nora заповнити, обчислити, відсортувати або форматувати вашу книгу.",
    ),
    ("Nora wants to:", "Nora хоче:"),
    ("Nora|Allow", "Дозволити"),
    ("Refuse", "Відмовити"),
    ("Read the workbook", "Прочитати книгу"),
    ("Run {command}", "Виконати {command}"),
    ("Run {count} commands", "Виконати {count} команд"),
    ("Select \"{text}\"", "Вибрати \"{text}\""),
    ("Type \"{text}\"", "Ввести \"{text}\""),
    ("Look at page {page}", "Переглянути сторінку {page}"),
    ("Save the workbook", "Зберегти книгу"),
    ("Undo the last change", "Скасувати останню зміну"),
    ("There is nothing of Nora's to undo.", "Немає змін Nora, які можна скасувати."),
    ("Nora's change was made in another workbook.", "Зміну Nora внесено в іншу книгу."),
    (
        "The workbook has changed since Nora's change: undo it step by step with Undo.",
        "Книгу змінено після зміни Nora: скасуйте її крок за кроком за допомогою команди «Скасувати».",
    ),
    ("Nora|Stop", "Зупинити"),
    ("Stopped.", "Зупинено."),
    ("Nora did not answer in time.", "Nora не відповіла вчасно."),
    ("This tab was in the background: Nora could not act in the workbook.", "Ця вкладка була у фоновому режимі: Nora не могла виконати дію в книзі."),
    ("Nora|Resume", "Повторити"),
    ("Nora|Ask Nora", "Запитати Nora"),
    ("Nora|Nora, the Neoffice assistant", "Nora, асистентка Neoffice"),
    (
        "Nothing was done in the workbook: Nora could not act in it in time. Ask again if you still need it.",
        "У книзі нічого не було зроблено: Nora не встигла виконати дію в ній вчасно. Повторіть запит, якщо він ще потрібен.",
    ),
    ("Not all of this was done: part of it could not run in the workbook in time.", "Виконано не все: частину не вдалося запустити в книзі вчасно."),
    ("Nora could not be reached. Check the connection and try again.", "Не вдалося зв'язатися з Nora. Перевірте з'єднання та спробуйте ще раз."),
    ("Your session has expired. Sign in again.", "Ваш сеанс завершився. Увійдіть знову."),
    ("The server could not answer (error {status}). Try again in a moment.", "Сервер не зміг відповісти (помилка {status}). Спробуйте за хвилину."),
    ("Nora's answer could not be read.", "Не вдалося прочитати відповідь Nora."),
    (
        "This workbook is protected by a password: GridCraft can't save it encrypted, so the original stays untouched in the Drive.",
        "Цю книгу захищено паролем: GridCraft не може зберегти її зашифрованою, тож оригінал залишається без змін у Drive.",
    ),
    (
        "This workbook is reserved by its author and was opened read-only: GridCraft doesn't save over it, so the original stays untouched in the Drive.",
        "Цю книгу зарезервував її автор, і вона відкрита лише для читання: GridCraft не перезаписує її, тож оригінал у Drive залишається незмінним.",
    ),
    (
        "The browser did not let the editor read the clipboard. Paste with Ctrl+V (⌘V on a Mac).",
        "Браузер не дозволив редактору читати буфер обміну. Вставте за допомогою Ctrl+V (⌘V на Mac).",
    ),
];

/// The same in Vietnamese.
const VIETNAMESE: &[(&str, &str)] = &[
    ("Couldn't save {name}: {error}", "Không thể lưu {name}: {error}"),
    ("This workbook is opened from the page that hosts the editor.", "Sổ làm việc này được mở từ trang chứa trình soạn thảo."),
    ("This workbook is open for reading only: you can't change it.", "Sổ làm việc này chỉ được mở để đọc: bạn không thể thay đổi nó."),
    ("Assistant", "Trợ lý"),
    ("Show the Nora assistant pane (experimental)", "Hiển thị khung trợ lý Nora (thử nghiệm)"),
    ("Nora isn't available in this version yet", "Nora chưa khả dụng trong phiên bản này"),
    ("New conversation", "Cuộc trò chuyện mới"),
    ("Nora|Undo", "Hoàn tác"),
    ("Undo the last change Nora made to the workbook", "Hoàn tác thay đổi gần nhất mà Nora đã thực hiện trên sổ làm việc"),
    ("Ask Nora…", "Hỏi Nora…"),
    ("Send", "Gửi"),
    ("Nora is working…", "Nora đang làm việc…"),
    ("Nora is thinking…", "Nora đang suy nghĩ…"),
    ("Nora is reading the workbook…", "Nora đang đọc sổ làm việc…"),
    ("Nora is editing the workbook…", "Nora đang chỉnh sửa sổ làm việc…"),
    ("Nora is finishing up…", "Nora sắp xong…"),
    ("How can I help?", "Tôi có thể giúp gì?"),
    ("Undo this change", "Hoàn tác thay đổi này"),
    ("Summarise this workbook", "Tóm tắt sổ làm việc này"),
    ("Explain the formulas", "Giải thích các công thức"),
    ("Check the figures for errors", "Kiểm tra số liệu xem có lỗi không"),
    ("File it with a customer or a project", "Lưu vào khách hàng hoặc dự án"),
    ("Dictate", "Đọc chính tả"),
    ("Stop and keep what you said", "Dừng và giữ lại những gì bạn đã nói"),
    ("Writing down what you said…", "Đang ghi lại những gì bạn đã nói…"),
    ("I did not hear anything. Try again, a little closer to the microphone.", "Không nghe thấy gì. Hãy thử lại và nói gần micro hơn một chút."),
    ("The microphone is blocked. Allow it for this page, then try again.", "Micro đang bị chặn. Hãy cho phép truy cập cho trang này rồi thử lại."),
    ("No microphone found on this computer.", "Không tìm thấy micro trên máy tính này."),
    ("The dictation did not work. Try again, or type your request.", "Đọc chính tả không thành công. Hãy thử lại hoặc nhập yêu cầu của bạn."),
    ("Nora|Cancel", "Hủy"),
    ("Ask Nora to fill in, calculate, sort or format your workbook.", "Yêu cầu Nora điền, tính toán, sắp xếp hoặc định dạng sổ làm việc của bạn."),
    ("Nora wants to:", "Nora muốn:"),
    ("Nora|Allow", "Cho phép"),
    ("Refuse", "Từ chối"),
    ("Read the workbook", "Đọc sổ làm việc"),
    ("Run {command}", "Chạy {command}"),
    ("Run {count} commands", "Chạy {count} lệnh"),
    ("Select \"{text}\"", "Chọn \"{text}\""),
    ("Type \"{text}\"", "Nhập \"{text}\""),
    ("Look at page {page}", "Xem trang {page}"),
    ("Save the workbook", "Lưu sổ làm việc"),
    ("Undo the last change", "Hoàn tác thay đổi gần nhất"),
    ("There is nothing of Nora's to undo.", "Không có thay đổi nào của Nora để hoàn tác."),
    ("Nora's change was made in another workbook.", "Thay đổi của Nora được thực hiện trong một sổ làm việc khác."),
    (
        "The workbook has changed since Nora's change: undo it step by step with Undo.",
        "Sổ làm việc đã thay đổi kể từ thay đổi của Nora: hãy hoàn tác từng bước bằng lệnh Hoàn tác.",
    ),
    ("Nora|Stop", "Dừng"),
    ("Stopped.", "Đã dừng."),
    ("Nora did not answer in time.", "Nora không trả lời kịp thời."),
    ("This tab was in the background: Nora could not act in the workbook.", "Thẻ này đang ở chế độ nền: Nora không thể thao tác trong sổ tính."),
    ("Nora|Resume", "Tiếp tục"),
    ("Nora|Ask Nora", "Hỏi Nora"),
    ("Nora|Nora, the Neoffice assistant", "Nora, trợ lý của Neoffice"),
    (
        "Nothing was done in the workbook: Nora could not act in it in time. Ask again if you still need it.",
        "Chưa có gì được thực hiện trong sổ tính: Nora không kịp thao tác trong đó. Nếu vẫn cần, bạn hãy yêu cầu lại.",
    ),
    (
        "Not all of this was done: part of it could not run in the workbook in time.",
        "Không phải tất cả đã được thực hiện: một phần không thể chạy trong sổ tính kịp thời.",
    ),
    ("Nora could not be reached. Check the connection and try again.", "Không thể kết nối với Nora. Hãy kiểm tra kết nối và thử lại."),
    ("Your session has expired. Sign in again.", "Phiên của bạn đã hết hạn. Hãy đăng nhập lại."),
    ("The server could not answer (error {status}). Try again in a moment.", "Máy chủ không thể phản hồi (lỗi {status}). Hãy thử lại sau ít phút."),
    ("Nora's answer could not be read.", "Không thể đọc câu trả lời của Nora."),
    (
        "This workbook is protected by a password: GridCraft can't save it encrypted, so the original stays untouched in the Drive.",
        "Sổ làm việc này được bảo vệ bằng mật khẩu: GridCraft không thể lưu ở dạng mã hóa, nên bản gốc vẫn còn nguyên trên Drive.",
    ),
    (
        "This workbook is reserved by its author and was opened read-only: GridCraft doesn't save over it, so the original stays untouched in the Drive.",
        "Sổ tính này đã được tác giả đặt giữ và được mở ở chế độ chỉ đọc: GridCraft không ghi đè lên, nên bản gốc vẫn còn nguyên vẹn trên Drive.",
    ),
    (
        "The browser did not let the editor read the clipboard. Paste with Ctrl+V (⌘V on a Mac).",
        "Trình duyệt không cho phép trình soạn thảo đọc bộ nhớ tạm. Hãy dán bằng Ctrl+V (⌘V trên Mac).",
    ),
];

/// The same in Dutch.
const DUTCH: &[(&str, &str)] = &[
    ("Couldn't save {name}: {error}", "Kon {name} niet opslaan: {error}"),
    ("This workbook is opened from the page that hosts the editor.", "Deze werkmap wordt geopend vanaf de pagina waarop de editor staat."),
    ("This workbook is open for reading only: you can't change it.", "Deze werkmap is alleen geopend om te lezen: u kunt hem niet wijzigen."),
    ("Assistant", "Assistent"),
    ("Show the Nora assistant pane (experimental)", "Het assistentvenster van Nora tonen (experimenteel)"),
    ("Nora isn't available in this version yet", "Nora is nog niet beschikbaar in deze versie"),
    ("New conversation", "Nieuw gesprek"),
    ("Nora|Undo", "Ongedaan maken"),
    ("Undo the last change Nora made to the workbook", "De laatste wijziging die Nora in de werkmap heeft gemaakt ongedaan maken"),
    ("Ask Nora…", "Vraag Nora…"),
    ("Send", "Verzenden"),
    ("Nora is working…", "Nora is aan het werk…"),
    ("Nora is thinking…", "Nora denkt na…"),
    ("Nora is reading the workbook…", "Nora leest de werkmap…"),
    ("Nora is editing the workbook…", "Nora bewerkt de werkmap…"),
    ("Nora is finishing up…", "Nora is bijna klaar…"),
    ("How can I help?", "Waarmee kan ik je helpen?"),
    ("Undo this change", "Deze wijziging ongedaan maken"),
    ("Summarise this workbook", "Deze werkmap samenvatten"),
    ("Explain the formulas", "De formules uitleggen"),
    ("Check the figures for errors", "Controleer de cijfers op fouten"),
    ("File it with a customer or a project", "Opslaan bij een klant of in een project"),
    ("Dictate", "Dicteren"),
    ("Stop and keep what you said", "Stoppen en behouden wat je zei"),
    ("Writing down what you said…", "Nora schrijft op wat je zei…"),
    (
        "I did not hear anything. Try again, a little closer to the microphone.",
        "Ik heb niets gehoord. Probeer het opnieuw, iets dichter bij de microfoon.",
    ),
    (
        "The microphone is blocked. Allow it for this page, then try again.",
        "De microfoon is geblokkeerd. Sta toegang toe voor deze pagina en probeer het opnieuw.",
    ),
    ("No microphone found on this computer.", "Er is geen microfoon gevonden op deze computer."),
    ("The dictation did not work. Try again, or type your request.", "Dicteren is niet gelukt. Probeer het opnieuw of typ je verzoek."),
    ("Nora|Cancel", "Annuleren"),
    (
        "Ask Nora to fill in, calculate, sort or format your workbook.",
        "Vraag Nora om je werkmap in te vullen, te berekenen, te sorteren of op te maken.",
    ),
    ("Nora wants to:", "Nora wil:"),
    ("Nora|Allow", "Toestaan"),
    ("Refuse", "Weigeren"),
    ("Read the workbook", "De werkmap lezen"),
    ("Run {command}", "{command} uitvoeren"),
    ("Run {count} commands", "{count} opdrachten uitvoeren"),
    ("Select \"{text}\"", "\"{text}\" selecteren"),
    ("Type \"{text}\"", "\"{text}\" typen"),
    ("Look at page {page}", "Pagina {page} bekijken"),
    ("Save the workbook", "De werkmap opslaan"),
    ("Undo the last change", "De laatste wijziging ongedaan maken"),
    ("There is nothing of Nora's to undo.", "Er is geen wijziging van Nora om ongedaan te maken."),
    ("Nora's change was made in another workbook.", "De wijziging van Nora is in een andere werkmap gemaakt."),
    (
        "The workbook has changed since Nora's change: undo it step by step with Undo.",
        "De werkmap is veranderd sinds de wijziging van Nora: maak die stap voor stap ongedaan met Ongedaan maken.",
    ),
    ("Nora|Stop", "Stoppen"),
    ("Stopped.", "Gestopt."),
    ("Nora did not answer in time.", "Nora heeft niet op tijd geantwoord."),
    (
        "This tab was in the background: Nora could not act in the workbook.",
        "Dit tabblad stond op de achtergrond: Nora kon niet handelen in de werkmap.",
    ),
    ("Nora|Resume", "Hervatten"),
    ("Nora|Ask Nora", "Nora vragen"),
    ("Nora|Nora, the Neoffice assistant", "Nora, de Neoffice-assistente"),
    (
        "Nothing was done in the workbook: Nora could not act in it in time. Ask again if you still need it.",
        "Er is niets gedaan in de werkmap: Nora kon er op tijd niet in handelen. Vraag het opnieuw als u het nog nodig heeft.",
    ),
    (
        "Not all of this was done: part of it could not run in the workbook in time.",
        "Niet alles is gedaan: een deel kon op tijd niet in de werkmap worden uitgevoerd.",
    ),
    (
        "Nora could not be reached. Check the connection and try again.",
        "Nora kon niet worden bereikt. Controleer de verbinding en probeer het opnieuw.",
    ),
    ("Your session has expired. Sign in again.", "Je sessie is verlopen. Meld je opnieuw aan."),
    (
        "The server could not answer (error {status}). Try again in a moment.",
        "De server kon niet antwoorden (fout {status}). Probeer het zo meteen opnieuw.",
    ),
    ("Nora's answer could not be read.", "Het antwoord van Nora kon niet worden gelezen."),
    (
        "This workbook is protected by a password: GridCraft can't save it encrypted, so the original stays untouched in the Drive.",
        "Deze werkmap is beveiligd met een wachtwoord: GridCraft kan hem niet versleuteld opslaan, dus het origineel blijft ongewijzigd op Drive.",
    ),
    (
        "This workbook is reserved by its author and was opened read-only: GridCraft doesn't save over it, so the original stays untouched in the Drive.",
        "Deze werkmap is door de auteur gereserveerd en alleen-lezen geopend: GridCraft slaat er niet overheen op, dus het origineel blijft ongewijzigd op Drive.",
    ),
    (
        "The browser did not let the editor read the clipboard. Paste with Ctrl+V (⌘V on a Mac).",
        "De browser stond de editor niet toe het klembord te lezen. Plak met Ctrl+V (⌘V op een Mac).",
    ),
];

/// The same in Romanian.
const ROMANIAN: &[(&str, &str)] = &[
    ("Couldn't save {name}: {error}", "Nu s-a putut salva {name}: {error}"),
    ("This workbook is opened from the page that hosts the editor.", "Acest registru este deschis din pagina care găzduiește editorul."),
    (
        "This workbook is open for reading only: you can't change it.",
        "Acest registru de lucru este deschis doar pentru citire: nu îl puteți modifica.",
    ),
    ("Assistant", "Asistent"),
    ("Show the Nora assistant pane (experimental)", "Afișează panoul asistentului Nora (experimental)"),
    ("Nora isn't available in this version yet", "Nora nu este încă disponibilă în această versiune"),
    ("New conversation", "Conversație nouă"),
    ("Nora|Undo", "Anulare acțiune"),
    ("Undo the last change Nora made to the workbook", "Anulați ultima modificare făcută de Nora în registru"),
    ("Ask Nora…", "Întrebați-o pe Nora…"),
    ("Send", "Trimitere"),
    ("Nora is working…", "Nora lucrează…"),
    ("Nora is thinking…", "Nora se gândește…"),
    ("Nora is reading the workbook…", "Nora citește registrul…"),
    ("Nora is editing the workbook…", "Nora editează registrul…"),
    ("Nora is finishing up…", "Nora finalizează…"),
    ("How can I help?", "Cu ce vă pot ajuta?"),
    ("Undo this change", "Anulați această modificare"),
    ("Summarise this workbook", "Rezumați acest registru"),
    ("Explain the formulas", "Explicați formulele"),
    ("Check the figures for errors", "Verificați cifrele pentru erori"),
    ("File it with a customer or a project", "Clasează la un client sau într-un proiect"),
    ("Dictate", "Dictați"),
    ("Stop and keep what you said", "Opriți și păstrați ce ați spus"),
    ("Writing down what you said…", "Nora notează ce ați spus…"),
    (
        "I did not hear anything. Try again, a little closer to the microphone.",
        "Nu s-a auzit nimic. Încercați din nou, puțin mai aproape de microfon.",
    ),
    (
        "The microphone is blocked. Allow it for this page, then try again.",
        "Microfonul este blocat. Permiteți accesul pentru această pagină, apoi încercați din nou.",
    ),
    ("No microphone found on this computer.", "Nu s-a găsit niciun microfon pe acest computer."),
    ("The dictation did not work. Try again, or type your request.", "Dictarea nu a funcționat. Încercați din nou sau scrieți solicitarea."),
    ("Nora|Cancel", "Anulare"),
    (
        "Ask Nora to fill in, calculate, sort or format your workbook.",
        "Cereți Norei să completeze, să calculeze, să sorteze sau să formateze registrul dumneavoastră.",
    ),
    ("Nora wants to:", "Nora dorește să:"),
    ("Nora|Allow", "Permitere"),
    ("Refuse", "Refuzare"),
    ("Read the workbook", "Citirea registrului"),
    ("Run {command}", "Executare {command}"),
    ("Run {count} commands", "Executare {count} comenzi"),
    ("Select \"{text}\"", "Selectare \"{text}\""),
    ("Type \"{text}\"", "Tastare \"{text}\""),
    ("Look at page {page}", "Consultare pagina {page}"),
    ("Save the workbook", "Salvare registru"),
    ("Undo the last change", "Anulare ultimă modificare"),
    ("There is nothing of Nora's to undo.", "Nu există nicio modificare a Norei de anulat."),
    ("Nora's change was made in another workbook.", "Modificarea Norei a fost făcută într-un alt registru."),
    (
        "The workbook has changed since Nora's change: undo it step by step with Undo.",
        "Registrul s-a schimbat de la modificarea Norei: anulați-o pas cu pas cu Anulare acțiune.",
    ),
    ("Nora|Stop", "Oprire"),
    ("Stopped.", "Oprit."),
    ("Nora did not answer in time.", "Nora nu a răspuns la timp."),
    (
        "This tab was in the background: Nora could not act in the workbook.",
        "Această filă era în fundal: Nora nu a putut acționa în registrul de calcul.",
    ),
    ("Nora|Resume", "Reluare"),
    ("Nora|Ask Nora", "Întrebați-o pe Nora"),
    ("Nora|Nora, the Neoffice assistant", "Nora, asistenta Neoffice"),
    (
        "Nothing was done in the workbook: Nora could not act in it in time. Ask again if you still need it.",
        "Nu s-a făcut nimic în registrul de calcul: Nora nu a putut acționa în el la timp. Cereți din nou dacă mai aveți nevoie.",
    ),
    (
        "Not all of this was done: part of it could not run in the workbook in time.",
        "Nu s-a făcut totul: o parte nu a putut fi executată în registrul de calcul la timp.",
    ),
    ("Nora could not be reached. Check the connection and try again.", "Nu s-a putut contacta Nora. Verificați conexiunea și încercați din nou."),
    ("Your session has expired. Sign in again.", "Sesiunea dumneavoastră a expirat. Conectați-vă din nou."),
    (
        "The server could not answer (error {status}). Try again in a moment.",
        "Serverul nu a putut răspunde (eroare {status}). Încercați din nou peste puțin timp.",
    ),
    ("Nora's answer could not be read.", "Răspunsul Norei nu a putut fi citit."),
    (
        "This workbook is protected by a password: GridCraft can't save it encrypted, so the original stays untouched in the Drive.",
        "Acest registru este protejat prin parolă: GridCraft nu îl poate salva criptat, așa că originalul rămâne neatins în Drive.",
    ),
    (
        "This workbook is reserved by its author and was opened read-only: GridCraft doesn't save over it, so the original stays untouched in the Drive.",
        "Acest registru de lucru este rezervat de autorul său și a fost deschis doar pentru citire: GridCraft nu îl suprascrie, astfel originalul rămâne neatins în Drive.",
    ),
    (
        "The browser did not let the editor read the clipboard. Paste with Ctrl+V (⌘V on a Mac).",
        "Browserul nu i-a permis editorului să citească clipboard-ul. Lipiți cu Ctrl+V (⌘V pe Mac).",
    ),
];

// The status bar (tabs.rs `status_bar`): upstream writes its Sum, Count and Average, its macro and circular-reference
// notices and its zoom buttons' tooltips in English. Neoffice has them in French, German, Italian and Spanish only, the
// languages its customers read; every other language shows them as upstream does. A language's own catalog still wins
// (Italian has `Zoom In` and `Zoom Out`). Each table has the same English strings, in the same order.

/// The status bar in French.
const STATUS_BAR_FRENCH: &[(&str, &str)] = &[
    ("Sum: {value}", "Somme : {value}"),
    ("Count: {value}", "Nb (non vides) : {value}"),
    ("Average: {value}", "Moyenne : {value}"),
    ("Macros preserved (not executed)", "Macros conservées (non exécutées)"),
    ("Circular References: {cell}", "Références circulaires : {cell}"),
    ("Zoom In", "Zoom avant"),
    ("Zoom Out", "Zoom arrière"),
];

/// The status bar in German.
const STATUS_BAR_GERMAN: &[(&str, &str)] = &[
    ("Sum: {value}", "Summe: {value}"),
    ("Count: {value}", "Anzahl: {value}"),
    ("Average: {value}", "Mittelwert: {value}"),
    ("Macros preserved (not executed)", "Makros erhalten (nicht ausgeführt)"),
    ("Circular References: {cell}", "Zirkelbezug: {cell}"),
    ("Zoom In", "Vergrößern"),
    ("Zoom Out", "Verkleinern"),
];

/// The status bar in Italian.
const STATUS_BAR_ITALIAN: &[(&str, &str)] = &[
    ("Sum: {value}", "Somma: {value}"),
    ("Count: {value}", "Conteggio: {value}"),
    ("Average: {value}", "Media: {value}"),
    ("Macros preserved (not executed)", "Macro conservate (non eseguite)"),
    ("Circular References: {cell}", "Riferimenti circolari: {cell}"),
    ("Zoom In", "Ingrandisci"),
    ("Zoom Out", "Riduci"),
];

/// The status bar in Spanish.
const STATUS_BAR_SPANISH: &[(&str, &str)] = &[
    ("Sum: {value}", "Suma: {value}"),
    ("Count: {value}", "Recuento: {value}"),
    ("Average: {value}", "Promedio: {value}"),
    ("Macros preserved (not executed)", "Macros conservadas (no ejecutadas)"),
    ("Circular References: {cell}", "Referencias circulares: {cell}"),
    ("Zoom In", "Acercar"),
    ("Zoom Out", "Alejar"),
];

// //// Neoffice — upstream's interface words left in English in a French workbook (the tester of 01.12): the cell menu's, the
// //// password window's, About's, the filter list's, Paste Special's, the Data tab's Advanced and Slicer, File › Options' and the
// //// new WordArt's text. In the languages of the status bar's words, as those are (a language's own catalog still wins: German
// //// has the cell menu's); each table has the same English strings, in the same order. Haiku, 01.12.2026, the French read against
// //// Excel's.

/// Upstream's interface words in French.
const INTERFACE_FRENCH: &[(&str, &str)] = &[
    ("Insert…", "Insérer…"),
    ("Delete…", "Supprimer…"),
    ("Filter by Selected Cell's Value", "Filtrer par la valeur de la cellule sélectionnée"),
    ("New Comment", "Nouveau commentaire"),
    ("Pick From Drop-down List…", "Choisir dans la liste déroulante…"),
    ("Define Name…", "Définir un nom…"),
    ("Link…", "Lien…"),
    ("Password", "Mot de passe"),
    ("Password:", "Mot de passe :"),
    ("Show password", "Afficher le mot de passe"),
    ("Read Only", "Lecture seule"),
    ("Cancel", "Annuler"),
    ("The password is incorrect.", "Le mot de passe est incorrect."),
    (
        "'{file}' is reserved by its author. Enter the password to modify it, or open it read-only.",
        "« {file} » est réservé par son auteur. Saisissez le mot de passe pour le modifier, ou ouvrez-le en lecture seule.",
    ),
    ("'{file}' is protected.", "« {file} » est protégé."),
    ("This workbook", "Ce classeur"),
    ("About {name}", "À propos de {name}"),
    ("A clean-room, open-source, Rust-native spreadsheet.", "Un tableur open source, écrit de zéro en Rust."),
    ("Open source under MIT OR Apache-2.0.", "Open source, sous licence MIT OR Apache-2.0."),
    ("Version {version}", "Version {version}"),
    ("Built from {commit}", "Compilé à partir de {commit}"),
    ("Your text here", "Votre texte ici"),
    ("Sort Ascending", "Trier par ordre croissant"),
    ("Sort Descending", "Trier par ordre décroissant"),
    ("Search", "Rechercher"),
    ("(Select All)", "(Sélectionner tout)"),
    ("(Select All Search Results)", "(Sélectionner tous les résultats de la recherche)"),
    ("Clear Filter", "Effacer le filtre"),
    ("Apply", "Appliquer"),
    ("Paste Special", "Collage spécial"),
    ("Advanced", "Avancé"),
    ("Advanced Filter", "Filtre avancé"),
    ("Slicer", "Segment"),
    ("Insert a slicer to filter a table", "Insérer un segment pour filtrer un tableau"),
    ("Highlight the active cell's row", "Mettre en évidence la ligne de la cellule active"),
    ("Options|Editing", "Options d'édition"),
    ("Display options for this workbook", "Options d'affichage de ce classeur"),
    ("Show horizontal scroll bar", "Afficher la barre de défilement horizontale"),
    ("Show vertical scroll bar", "Afficher la barre de défilement verticale"),
    ("Show sheet tabs", "Afficher les onglets de classeur"),
];

/// Upstream's interface words in German.
const INTERFACE_GERMAN: &[(&str, &str)] = &[
    ("Insert…", "Einfügen…"),
    ("Delete…", "Löschen…"),
    ("Filter by Selected Cell's Value", "Nach Wert der ausgewählten Zelle filtern"),
    ("New Comment", "Neuer Kommentar"),
    ("Pick From Drop-down List…", "Aus Dropdown-Liste auswählen…"),
    ("Define Name…", "Namen definieren…"),
    ("Link…", "Link…"),
    ("Password", "Passwort"),
    ("Password:", "Passwort:"),
    ("Show password", "Passwort anzeigen"),
    ("Read Only", "Schreibgeschützt"),
    ("Cancel", "Abbrechen"),
    ("The password is incorrect.", "Das Passwort ist falsch."),
    (
        "'{file}' is reserved by its author. Enter the password to modify it, or open it read-only.",
        "«{file}» ist vom Autor reserviert. Geben Sie das Passwort ein, um es zu ändern, oder öffnen Sie es schreibgeschützt.",
    ),
    ("'{file}' is protected.", "«{file}» ist geschützt."),
    ("This workbook", "Diese Arbeitsmappe"),
    ("About {name}", "Info zu {name}"),
    (
        "A clean-room, open-source, Rust-native spreadsheet.",
        "Ein quelloffenes, in Rust geschriebenes Tabellenkalkulationsprogramm, entwickelt ohne Übernahme fremden Codes.",
    ),
    ("Open source under MIT OR Apache-2.0.", "Open Source unter MIT OR Apache-2.0."),
    ("Version {version}", "Version {version}"),
    ("Built from {commit}", "Erstellt aus {commit}"),
    ("Your text here", "Ihr Text hier"),
    ("Sort Ascending", "Aufsteigend sortieren"),
    ("Sort Descending", "Absteigend sortieren"),
    ("Search", "Suchen"),
    ("(Select All)", "(Alles auswählen)"),
    ("(Select All Search Results)", "(Alle Suchergebnisse auswählen)"),
    ("Clear Filter", "Filter löschen"),
    ("Apply", "Anwenden"),
    ("Paste Special", "Inhalte einfügen"),
    ("Advanced", "Erweitert"),
    ("Advanced Filter", "Erweiterter Filter"),
    ("Slicer", "Datenschnitt"),
    ("Insert a slicer to filter a table", "Einen Datenschnitt zum Filtern einer Tabelle einfügen"),
    ("Highlight the active cell's row", "Zeile der aktiven Zelle hervorheben"),
    ("Options|Editing", "Bearbeiten"),
    ("Display options for this workbook", "Anzeigeoptionen für diese Arbeitsmappe"),
    ("Show horizontal scroll bar", "Horizontale Bildlaufleiste anzeigen"),
    ("Show vertical scroll bar", "Vertikale Bildlaufleiste anzeigen"),
    ("Show sheet tabs", "Blattregisterkarten anzeigen"),
];

/// Upstream's interface words in Italian.
const INTERFACE_ITALIAN: &[(&str, &str)] = &[
    ("Insert…", "Inserisci…"),
    ("Delete…", "Elimina…"),
    ("Filter by Selected Cell's Value", "Filtra per valore della cella selezionata"),
    ("New Comment", "Nuovo commento"),
    ("Pick From Drop-down List…", "Scegli dall'elenco a discesa…"),
    ("Define Name…", "Definisci nome…"),
    ("Link…", "Collegamento…"),
    ("Password", "Password"),
    ("Password:", "Password:"),
    ("Show password", "Mostra password"),
    ("Read Only", "Sola lettura"),
    ("Cancel", "Annulla"),
    ("The password is incorrect.", "La password non è corretta."),
    (
        "'{file}' is reserved by its author. Enter the password to modify it, or open it read-only.",
        "“{file}” è riservato dal suo autore. Inserisci la password per modificarlo oppure aprilo in sola lettura.",
    ),
    ("'{file}' is protected.", "“{file}” è protetto."),
    ("This workbook", "Questa cartella di lavoro"),
    ("About {name}", "Informazioni su {name}"),
    (
        "A clean-room, open-source, Rust-native spreadsheet.",
        "Un foglio di calcolo open source, scritto in Rust e sviluppato senza riutilizzo di codice proprietario.",
    ),
    ("Open source under MIT OR Apache-2.0.", "Open source con licenza MIT OR Apache-2.0."),
    ("Version {version}", "Versione {version}"),
    ("Built from {commit}", "Compilato da {commit}"),
    ("Your text here", "Il tuo testo qui"),
    ("Sort Ascending", "Ordina crescente"),
    ("Sort Descending", "Ordina decrescente"),
    ("Search", "Cerca"),
    ("(Select All)", "(Seleziona tutto)"),
    ("(Select All Search Results)", "(Seleziona tutti i risultati della ricerca)"),
    ("Clear Filter", "Cancella filtro"),
    ("Apply", "Applica"),
    ("Paste Special", "Incolla speciale"),
    ("Advanced", "Avanzate"),
    ("Advanced Filter", "Filtro avanzato"),
    ("Slicer", "Filtro dati"),
    ("Insert a slicer to filter a table", "Inserisci un filtro dati per filtrare una tabella"),
    ("Highlight the active cell's row", "Evidenzia la riga della cella attiva"),
    ("Options|Editing", "Modifica"),
    ("Display options for this workbook", "Opzioni di visualizzazione per questa cartella di lavoro"),
    ("Show horizontal scroll bar", "Mostra barra di scorrimento orizzontale"),
    ("Show vertical scroll bar", "Mostra barra di scorrimento verticale"),
    ("Show sheet tabs", "Mostra schede dei fogli"),
];

/// Upstream's interface words in Spanish.
const INTERFACE_SPANISH: &[(&str, &str)] = &[
    ("Insert…", "Insertar…"),
    ("Delete…", "Eliminar…"),
    ("Filter by Selected Cell's Value", "Filtrar por el valor de la celda seleccionada"),
    ("New Comment", "Nuevo comentario"),
    ("Pick From Drop-down List…", "Elegir de la lista desplegable…"),
    ("Define Name…", "Definir nombre…"),
    ("Link…", "Hipervínculo…"),
    ("Password", "Contraseña"),
    ("Password:", "Contraseña:"),
    ("Show password", "Mostrar contraseña"),
    ("Read Only", "Solo lectura"),
    ("Cancel", "Cancelar"),
    ("The password is incorrect.", "La contraseña no es correcta."),
    (
        "'{file}' is reserved by its author. Enter the password to modify it, or open it read-only.",
        "«{file}» está reservado por su autor. Introduzca la contraseña para modificarlo o ábralo en solo lectura.",
    ),
    ("'{file}' is protected.", "«{file}» está protegido."),
    ("This workbook", "Este libro"),
    ("About {name}", "Acerca de {name}"),
    (
        "A clean-room, open-source, Rust-native spreadsheet.",
        "Una hoja de cálculo de código abierto, escrita en Rust y desarrollada sin reutilizar código propietario.",
    ),
    ("Open source under MIT OR Apache-2.0.", "Código abierto bajo MIT OR Apache-2.0."),
    ("Version {version}", "Versión {version}"),
    ("Built from {commit}", "Compilado desde {commit}"),
    ("Your text here", "Su texto aquí"),
    ("Sort Ascending", "Orden ascendente"),
    ("Sort Descending", "Orden descendente"),
    ("Search", "Buscar"),
    ("(Select All)", "(Seleccionar todo)"),
    ("(Select All Search Results)", "(Seleccionar todos los resultados de la búsqueda)"),
    ("Clear Filter", "Borrar filtro"),
    ("Apply", "Aplicar"),
    ("Paste Special", "Pegado especial"),
    ("Advanced", "Avanzadas"),
    ("Advanced Filter", "Filtro avanzado"),
    ("Slicer", "Segmentación de datos"),
    ("Insert a slicer to filter a table", "Insertar una segmentación de datos para filtrar una tabla"),
    ("Highlight the active cell's row", "Resaltar la fila de la celda activa"),
    ("Options|Editing", "Edición"),
    ("Display options for this workbook", "Opciones de visualización de este libro"),
    ("Show horizontal scroll bar", "Mostrar barra de desplazamiento horizontal"),
    ("Show vertical scroll bar", "Mostrar barra de desplazamiento vertical"),
    ("Show sheet tabs", "Mostrar etiquetas de hoja"),
];

// //// Neoffice — see INTERFACE_FRENCH.
fn interface(language: Language) -> Option<&'static [(&'static str, &'static str)]> {
    match language {
        Language::Fr => Some(INTERFACE_FRENCH),
        Language::De => Some(INTERFACE_GERMAN),
        Language::It => Some(INTERFACE_ITALIAN),
        Language::Es => Some(INTERFACE_SPANISH),
        _ => None,
    }
}

/// `text` in `language`, when Neoffice has translated it. English has nothing to translate.
pub(super) fn added(language: Language, text: &str) -> Option<&'static str> {
    table(language)
        .and_then(|table| find(table, text))
        .or_else(|| status_bar(language).and_then(|table| find(table, text)))
        // //// Neoffice — and the notices of an import (IMPORT_FRENCH).
        .or_else(|| import_notices(language).and_then(|table| find(table, text)))
        // //// Neoffice — and upstream's interface words left in English (INTERFACE_FRENCH).
        .or_else(|| interface(language).and_then(|table| find(table, text)))
}

// //// Neoffice — the notices of an import (.xls, .xlsb, .ods), which the formats crate (gridcraft-xlsx: xls.rs, xlsb.rs, ods.rs)
// //// writes in English and upstream's catalogs do not have: a French workbook imported from an .xls said « Imported from an
// //// Excel 97-2003 (.xls) workbook… » in English, in the Drive of the Suite. In the languages of the status bar's words;
// //// `file.open` joins a workbook's notices with a blank line, and the message box asks for each one
// //// (`Language::tr_paragraphs`). Each table has the same English strings, in the same order.
/// The import notices in French.
const IMPORT_FRENCH: &[(&str, &str)] = &[
    (
        "Imported from an Excel 97-2003 (.xls) workbook: values, formulas, cell formatting, merged cells, column widths, row heights, defined names and data validation were read. Charts, pictures, comments and other features are not imported yet. Save as .xlsx; saving .xls is not supported.",
        "Importé d'un classeur Excel 97-2003 (.xls) : les valeurs, les formules, la mise en forme des cellules, les cellules fusionnées, les largeurs de colonnes, les hauteurs de lignes, les noms définis et la validation des données ont été lus. Les graphiques, les images, les commentaires et les autres éléments ne sont pas encore importés. Enregistrez le fichier au format .xlsx ; l'enregistrement au format .xls n'est pas pris en charge.",
    ),
    (
        "Some cell formatting records were shorter than expected; the formatting present was kept.",
        "Certains enregistrements de mise en forme des cellules étaient plus courts que prévu ; la mise en forme présente a été conservée.",
    ),
    ("Dialog sheets and unreadable sheets were skipped.", "Les feuilles de boîte de dialogue et les feuilles illisibles ont été ignorées."),
    (
        "Some number formats were shorter than their declared length; the characters present were kept.",
        "Certains formats de nombre étaient plus courts que leur longueur déclarée ; les caractères présents ont été conservés.",
    ),
    (
        "Some cells refer to missing shared strings and were left empty.",
        "Certaines cellules font référence à des chaînes partagées absentes et ont été laissées vides.",
    ),
    (
        "What-if data tables are not supported; their values were kept.",
        "Les tables de données (hypothèses) ne sont pas prises en charge ; leurs valeurs ont été conservées.",
    ),
    ("Hyperlinks in .xls files are not imported yet.", "Les liens hypertexte des fichiers .xls ne sont pas encore importés."),
    (
        "PivotTables in .xls files are not imported yet; their values were kept.",
        "Les tableaux croisés dynamiques des fichiers .xls ne sont pas encore importés ; leurs valeurs ont été conservées.",
    ),
    ("Macro names were skipped.", "Les noms de macros ont été ignorés."),
    (
        "Chart sheets in .xls files are not imported yet and were skipped.",
        "Les feuilles de graphique des fichiers .xls ne sont pas encore importées et ont été ignorées.",
    ),
    ("Excel 4.0 macro sheets were skipped.", "Les feuilles de macros Excel 4.0 ont été ignorées."),
    (
        "VBA modules and other non-worksheet sheets were skipped.",
        "Les modules VBA et les autres feuilles qui ne sont pas des feuilles de calcul ont été ignorés.",
    ),
    (
        "ODS data-only import: formulas become their saved results and will not recalculate. Source formatting, charts, images and other features are not imported. Save a new .xlsx file; ODS saving is not supported.",
        "Importation des données uniquement depuis un fichier ODS : les formules sont remplacées par leurs résultats enregistrés et ne seront pas recalculées. La mise en forme d'origine, les graphiques, les images et les autres éléments ne sont pas importés. Enregistrez un nouveau fichier .xlsx ; l'enregistrement au format ODS n'est pas pris en charge.",
    ),
    (
        "Some ODS sheet names were shortened or renamed to valid, unique XLSX sheet names.",
        "Certains noms de feuilles ODS ont été raccourcis ou renommés en noms de feuilles XLSX valides et uniques.",
    ),
    (
        "Some ODS values or formula caches were unsupported or missing; their displayed text (or raw value) was kept as text. A formula without either is marked [Unavailable ODS formula result].",
        "Certaines valeurs ou certains résultats de formules ODS n'étaient pas pris en charge ou manquaient ; leur texte affiché (ou leur valeur brute) a été conservé en tant que texte. Une formule sans l'un ni l'autre est marquée [Unavailable ODS formula result].",
    ),
    ("XLSB non-worksheet sheets were skipped.", "Les feuilles XLSB qui ne sont pas des feuilles de calcul ont été ignorées."),
    (
        "{count} items in this file were handled differently. First: {first}",
        "{count} éléments de ce fichier ont été traités différemment. Première remarque : {first}",
    ),
    (
        "Some comments or drawing objects in .xls files could not be read and were skipped.",
        "Certains commentaires ou objets graphiques des fichiers .xls n'ont pas pu être lus et ont été ignorés.",
    ),
    ("Charts in .xls files are not imported yet.", "Les graphiques des fichiers .xls ne sont pas encore importés."),
    ("Some pictures in .xls files were skipped.", "Certaines images des fichiers .xls ont été ignorées."),
    (
        "Some conditional formatting in .xls files was not imported.",
        "Une partie de la mise en forme conditionnelle des fichiers .xls n'a pas été importée.",
    ),
    (
        "Some data validation rules in .xls files could not be read and were skipped.",
        "Certaines règles de validation des données des fichiers .xls n'ont pas pu être lues et ont été ignorées.",
    ),
    (
        "Some data validation records in .xls files were ignored, as Excel ignores them: they have no DVal record before them, or come after the number of rules it gives.",
        "Certains enregistrements de validation des données des fichiers .xls ont été ignorés, comme le fait Excel : ils n'ont pas d'enregistrement DVal qui les précède, ou ils viennent après le nombre de règles qu'il indique.",
    ),
    (
        "Some formulas use syntax GridCraft can't parse yet; their saved results were kept as values.",
        "Certaines formules utilisent une syntaxe que GridCraft ne sait pas encore lire ; leurs résultats enregistrés ont été conservés sous forme de valeurs.",
    ),
    (
        "what-if data tables are not supported; kept their values",
        "Les tables de données (hypothèses) ne sont pas prises en charge ; leurs valeurs ont été conservées.",
    ),
    (
        "XLSB import: formatting, charts, images, macros and other features are not imported; dates, currency and percentages may display as numbers. Save a new .xlsx file; XLSB saving is not supported.",
        "Import d'un fichier XLSB : la mise en forme, les graphiques, les images, les macros et les autres éléments ne sont pas importés ; les dates, les devises et les pourcentages peuvent s'afficher sous forme de nombres. Enregistrez un nouveau fichier .xlsx ; l'enregistrement au format XLSB n'est pas pris en charge.",
    ),
    (
        "XLSB: unresolved or non-workbook external links kept their cached values; their targets could not be preserved",
        "XLSB : les liens externes non résolus ou ne pointant pas vers un classeur ont conservé leurs valeurs en cache ; leurs cibles n'ont pas pu être conservées.",
    ),
    (
        "XLSB: formulas referencing unresolved external links were replaced with their cached values",
        "XLSB : les formules qui renvoient à des liens externes non résolus ont été remplacées par leurs valeurs en cache.",
    ),
];

/// The import notices in German.
const IMPORT_GERMAN: &[(&str, &str)] = &[
    (
        "Imported from an Excel 97-2003 (.xls) workbook: values, formulas, cell formatting, merged cells, column widths, row heights, defined names and data validation were read. Charts, pictures, comments and other features are not imported yet. Save as .xlsx; saving .xls is not supported.",
        "Import aus einer Arbeitsmappe im Format Excel 97-2003 (.xls): Werte, Formeln, Zellformatierung, verbundene Zellen, Spaltenbreiten, Zeilenhöhen, definierte Namen und Datenüberprüfung wurden gelesen. Diagramme, Bilder, Kommentare und weitere Elemente werden noch nicht importiert. Speichern Sie als .xlsx; das Speichern als .xls wird nicht unterstützt.",
    ),
    (
        "Some cell formatting records were shorter than expected; the formatting present was kept.",
        "Einige Formatierungsdatensätze der Zellen waren kürzer als erwartet; die vorhandene Formatierung wurde beibehalten.",
    ),
    ("Dialog sheets and unreadable sheets were skipped.", "Dialogblätter und nicht lesbare Tabellenblätter wurden übersprungen."),
    (
        "Some number formats were shorter than their declared length; the characters present were kept.",
        "Einige Zahlenformate waren kürzer als ihre angegebene Länge; die vorhandenen Zeichen wurden beibehalten.",
    ),
    (
        "Some cells refer to missing shared strings and were left empty.",
        "Einige Zellen verweisen auf fehlende gemeinsame Zeichenfolgen und wurden leer gelassen.",
    ),
    (
        "What-if data tables are not supported; their values were kept.",
        "Datentabellen für Was-wäre-wenn-Analysen werden nicht unterstützt; ihre Werte wurden beibehalten.",
    ),
    ("Hyperlinks in .xls files are not imported yet.", "Hyperlinks in .xls-Dateien werden noch nicht importiert."),
    (
        "PivotTables in .xls files are not imported yet; their values were kept.",
        "Pivot-Tabellen in .xls-Dateien werden noch nicht importiert; ihre Werte wurden beibehalten.",
    ),
    ("Macro names were skipped.", "Makronamen wurden übersprungen."),
    (
        "Chart sheets in .xls files are not imported yet and were skipped.",
        "Diagrammblätter in .xls-Dateien werden noch nicht importiert und wurden übersprungen.",
    ),
    ("Excel 4.0 macro sheets were skipped.", "Makroblätter aus Excel 4.0 wurden übersprungen."),
    (
        "VBA modules and other non-worksheet sheets were skipped.",
        "VBA-Module und andere Blätter, die keine Tabellenblätter sind, wurden übersprungen.",
    ),
    (
        "ODS data-only import: formulas become their saved results and will not recalculate. Source formatting, charts, images and other features are not imported. Save a new .xlsx file; ODS saving is not supported.",
        "Import nur der Daten aus einer ODS-Datei: Formeln werden durch ihre gespeicherten Ergebnisse ersetzt und nicht neu berechnet. Die ursprüngliche Formatierung, Diagramme, Bilder und weitere Elemente werden nicht importiert. Speichern Sie eine neue .xlsx-Datei; das Speichern als ODS wird nicht unterstützt.",
    ),
    (
        "Some ODS sheet names were shortened or renamed to valid, unique XLSX sheet names.",
        "Einige ODS-Blattnamen wurden gekürzt oder in gültige, eindeutige XLSX-Blattnamen umbenannt.",
    ),
    (
        "Some ODS values or formula caches were unsupported or missing; their displayed text (or raw value) was kept as text. A formula without either is marked [Unavailable ODS formula result].",
        "Einige ODS-Werte oder gespeicherte Formelergebnisse wurden nicht unterstützt oder fehlten; ihr angezeigter Text (oder Rohwert) wurde als Text beibehalten. Eine Formel ohne beides ist mit [Unavailable ODS formula result] markiert.",
    ),
    ("XLSB non-worksheet sheets were skipped.", "XLSB-Blätter, die keine Tabellenblätter sind, wurden übersprungen."),
    (
        "{count} items in this file were handled differently. First: {first}",
        "{count} Elemente in dieser Datei wurden anders behandelt. Erste Meldung: {first}",
    ),
    (
        "Some comments or drawing objects in .xls files could not be read and were skipped.",
        "Einige Kommentare oder Zeichnungsobjekte in .xls-Dateien konnten nicht gelesen werden und wurden übersprungen.",
    ),
    ("Charts in .xls files are not imported yet.", "Diagramme in .xls-Dateien werden noch nicht importiert."),
    ("Some pictures in .xls files were skipped.", "Einige Bilder in .xls-Dateien wurden übersprungen."),
    ("Some conditional formatting in .xls files was not imported.", "Einige bedingte Formatierungen in .xls-Dateien wurden nicht importiert."),
    (
        "Some data validation rules in .xls files could not be read and were skipped.",
        "Einige Datenüberprüfungsregeln in .xls-Dateien konnten nicht gelesen werden und wurden übersprungen.",
    ),
    (
        "Some data validation records in .xls files were ignored, as Excel ignores them: they have no DVal record before them, or come after the number of rules it gives.",
        "Einige Datensätze zur Datenüberprüfung in .xls-Dateien wurden ignoriert, wie Excel es tut: Ihnen geht kein DVal-Datensatz voraus, oder sie stehen nach der Anzahl der Regeln, die er angibt.",
    ),
    (
        "Some formulas use syntax GridCraft can't parse yet; their saved results were kept as values.",
        "Einige Formeln verwenden eine Syntax, die GridCraft noch nicht lesen kann; ihre gespeicherten Ergebnisse wurden als Werte beibehalten.",
    ),
    (
        "what-if data tables are not supported; kept their values",
        "Datentabellen für Was-wäre-wenn-Analysen werden nicht unterstützt; ihre Werte wurden beibehalten.",
    ),
    (
        "XLSB import: formatting, charts, images, macros and other features are not imported; dates, currency and percentages may display as numbers. Save a new .xlsx file; XLSB saving is not supported.",
        "Import aus einer XLSB-Datei: Formatierung, Diagramme, Bilder, Makros und weitere Elemente werden nicht importiert; Datums-, Währungs- und Prozentwerte können als Zahlen angezeigt werden. Speichern Sie eine neue .xlsx-Datei; das Speichern als XLSB wird nicht unterstützt.",
    ),
    (
        "XLSB: unresolved or non-workbook external links kept their cached values; their targets could not be preserved",
        "XLSB: Nicht aufgelöste oder nicht auf eine Arbeitsmappe verweisende externe Verknüpfungen haben ihre zwischengespeicherten Werte behalten; ihre Ziele konnten nicht übernommen werden.",
    ),
    (
        "XLSB: formulas referencing unresolved external links were replaced with their cached values",
        "XLSB: Formeln, die auf nicht aufgelöste externe Verknüpfungen verweisen, wurden durch ihre zwischengespeicherten Werte ersetzt.",
    ),
];

/// The import notices in Italian.
const IMPORT_ITALIAN: &[(&str, &str)] = &[
    (
        "Imported from an Excel 97-2003 (.xls) workbook: values, formulas, cell formatting, merged cells, column widths, row heights, defined names and data validation were read. Charts, pictures, comments and other features are not imported yet. Save as .xlsx; saving .xls is not supported.",
        "Importato da una cartella di lavoro Excel 97-2003 (.xls): sono stati letti valori, formule, formattazione delle celle, celle unite, larghezze delle colonne, altezze delle righe, nomi definiti e convalida dei dati. Grafici, immagini, commenti e altre funzioni non sono ancora importati. Salva come .xlsx; il salvataggio in .xls non è supportato.",
    ),
    (
        "Some cell formatting records were shorter than expected; the formatting present was kept.",
        "Alcuni record di formattazione delle celle erano più corti del previsto; la formattazione presente è stata mantenuta.",
    ),
    ("Dialog sheets and unreadable sheets were skipped.", "I fogli di dialogo e i fogli illeggibili sono stati ignorati."),
    (
        "Some number formats were shorter than their declared length; the characters present were kept.",
        "Alcuni formati numerici erano più corti della lunghezza dichiarata; i caratteri presenti sono stati mantenuti.",
    ),
    (
        "Some cells refer to missing shared strings and were left empty.",
        "Alcune celle fanno riferimento a stringhe condivise mancanti e sono state lasciate vuote.",
    ),
    (
        "What-if data tables are not supported; their values were kept.",
        "Le tabelle dei dati di simulazione (ipotesi) non sono supportate; i relativi valori sono stati mantenuti.",
    ),
    ("Hyperlinks in .xls files are not imported yet.", "I collegamenti ipertestuali nei file .xls non sono ancora importati."),
    (
        "PivotTables in .xls files are not imported yet; their values were kept.",
        "Le tabelle pivot nei file .xls non sono ancora importate; i relativi valori sono stati mantenuti.",
    ),
    ("Macro names were skipped.", "I nomi delle macro sono stati ignorati."),
    (
        "Chart sheets in .xls files are not imported yet and were skipped.",
        "I fogli grafico nei file .xls non sono ancora importati e sono stati ignorati.",
    ),
    ("Excel 4.0 macro sheets were skipped.", "I fogli macro di Excel 4.0 sono stati ignorati."),
    ("VBA modules and other non-worksheet sheets were skipped.", "I moduli VBA e gli altri fogli che non sono fogli di lavoro sono stati ignorati."),
    (
        "ODS data-only import: formulas become their saved results and will not recalculate. Source formatting, charts, images and other features are not imported. Save a new .xlsx file; ODS saving is not supported.",
        "Importazione solo dei dati da un file ODS: le formule diventano i risultati salvati e non verranno ricalcolate. La formattazione di origine, i grafici, le immagini e altre funzioni non sono importati. Salva un nuovo file .xlsx; il salvataggio in ODS non è supportato.",
    ),
    (
        "Some ODS sheet names were shortened or renamed to valid, unique XLSX sheet names.",
        "Alcuni nomi dei fogli ODS sono stati abbreviati o rinominati in nomi di foglio XLSX validi e univoci.",
    ),
    (
        "Some ODS values or formula caches were unsupported or missing; their displayed text (or raw value) was kept as text. A formula without either is marked [Unavailable ODS formula result].",
        "Alcuni valori ODS o risultati di formule memorizzati non erano supportati o mancavano; il testo visualizzato (o il valore grezzo) è stato mantenuto come testo. Una formula senza entrambi è contrassegnata con [Unavailable ODS formula result].",
    ),
    ("XLSB non-worksheet sheets were skipped.", "I fogli XLSB che non sono fogli di lavoro sono stati ignorati."),
    (
        "{count} items in this file were handled differently. First: {first}",
        "{count} elementi di questo file sono stati gestiti in modo diverso. Primo avviso: {first}",
    ),
    (
        "Some comments or drawing objects in .xls files could not be read and were skipped.",
        "Alcuni commenti od oggetti grafici nei file .xls non sono stati letti e sono stati ignorati.",
    ),
    ("Charts in .xls files are not imported yet.", "I grafici nei file .xls non sono ancora importati."),
    ("Some pictures in .xls files were skipped.", "Alcune immagini nei file .xls sono state ignorate."),
    ("Some conditional formatting in .xls files was not imported.", "Alcune formattazioni condizionali nei file .xls non sono state importate."),
    (
        "Some data validation rules in .xls files could not be read and were skipped.",
        "Alcune regole di convalida dei dati nei file .xls non sono state lette e sono state ignorate.",
    ),
    (
        "Some data validation records in .xls files were ignored, as Excel ignores them: they have no DVal record before them, or come after the number of rules it gives.",
        "Alcuni record di convalida dei dati nei file .xls sono stati ignorati, come fa Excel: non hanno un record DVal che li precede, oppure compaiono dopo il numero di regole indicato.",
    ),
    (
        "Some formulas use syntax GridCraft can't parse yet; their saved results were kept as values.",
        "Alcune formule usano una sintassi che GridCraft non sa ancora analizzare; i relativi risultati salvati sono stati mantenuti come valori.",
    ),
    (
        "what-if data tables are not supported; kept their values",
        "Le tabelle dei dati di simulazione (ipotesi) non sono supportate; i relativi valori sono stati mantenuti.",
    ),
    (
        "XLSB import: formatting, charts, images, macros and other features are not imported; dates, currency and percentages may display as numbers. Save a new .xlsx file; XLSB saving is not supported.",
        "Importazione da un file XLSB: formattazione, grafici, immagini, macro e altre funzioni non sono importati; date, valute e percentuali possono essere visualizzate come numeri. Salva un nuovo file .xlsx; il salvataggio in XLSB non è supportato.",
    ),
    (
        "XLSB: unresolved or non-workbook external links kept their cached values; their targets could not be preserved",
        "XLSB: i collegamenti esterni non risolti o non verso una cartella di lavoro hanno mantenuto i valori memorizzati nella cache; le relative destinazioni non hanno potuto essere conservate.",
    ),
    (
        "XLSB: formulas referencing unresolved external links were replaced with their cached values",
        "XLSB: le formule che fanno riferimento a collegamenti esterni non risolti sono state sostituite con i loro valori memorizzati nella cache.",
    ),
];

/// The import notices in Spanish.
const IMPORT_SPANISH: &[(&str, &str)] = &[
    (
        "Imported from an Excel 97-2003 (.xls) workbook: values, formulas, cell formatting, merged cells, column widths, row heights, defined names and data validation were read. Charts, pictures, comments and other features are not imported yet. Save as .xlsx; saving .xls is not supported.",
        "Importado de un libro de Excel 97-2003 (.xls): se leyeron valores, fórmulas, formato de celdas, celdas combinadas, anchos de columna, alturas de fila, nombres definidos y validación de datos. Los gráficos, las imágenes, los comentarios y otras funciones todavía no se importan. Guarde como .xlsx; no se admite guardar en .xls.",
    ),
    (
        "Some cell formatting records were shorter than expected; the formatting present was kept.",
        "Algunos registros de formato de celda eran más cortos de lo esperado; se conservó el formato presente.",
    ),
    ("Dialog sheets and unreadable sheets were skipped.", "Se omitieron las hojas de diálogo y las hojas no legibles."),
    (
        "Some number formats were shorter than their declared length; the characters present were kept.",
        "Algunos formatos numéricos eran más cortos que su longitud declarada; se conservaron los caracteres presentes.",
    ),
    (
        "Some cells refer to missing shared strings and were left empty.",
        "Algunas celdas hacen referencia a cadenas compartidas inexistentes y se dejaron vacías.",
    ),
    (
        "What-if data tables are not supported; their values were kept.",
        "Las tablas de datos de hipótesis (análisis de escenarios) no se admiten; se conservaron sus valores.",
    ),
    ("Hyperlinks in .xls files are not imported yet.", "Los hipervínculos de los archivos .xls todavía no se importan."),
    (
        "PivotTables in .xls files are not imported yet; their values were kept.",
        "Las tablas dinámicas de los archivos .xls todavía no se importan; se conservaron sus valores.",
    ),
    ("Macro names were skipped.", "Se omitieron los nombres de las macros."),
    (
        "Chart sheets in .xls files are not imported yet and were skipped.",
        "Las hojas de gráfico de los archivos .xls todavía no se importan y se omitieron.",
    ),
    ("Excel 4.0 macro sheets were skipped.", "Se omitieron las hojas de macros de Excel 4.0."),
    ("VBA modules and other non-worksheet sheets were skipped.", "Se omitieron los módulos VBA y otras hojas que no son hojas de cálculo."),
    (
        "ODS data-only import: formulas become their saved results and will not recalculate. Source formatting, charts, images and other features are not imported. Save a new .xlsx file; ODS saving is not supported.",
        "Importación solo de datos desde un archivo ODS: las fórmulas se convierten en sus resultados guardados y no se volverán a calcular. No se importan el formato original, los gráficos, las imágenes ni otras funciones. Guarde un nuevo archivo .xlsx; no se admite guardar en ODS.",
    ),
    (
        "Some ODS sheet names were shortened or renamed to valid, unique XLSX sheet names.",
        "Algunos nombres de hoja ODS se acortaron o se renombraron a nombres de hoja XLSX válidos y únicos.",
    ),
    (
        "Some ODS values or formula caches were unsupported or missing; their displayed text (or raw value) was kept as text. A formula without either is marked [Unavailable ODS formula result].",
        "Algunos valores ODS o resultados de fórmulas guardados no eran compatibles o faltaban; se conservó su texto mostrado (o su valor sin formato) como texto. Una fórmula sin ninguno de los dos aparece marcada como [Unavailable ODS formula result].",
    ),
    ("XLSB non-worksheet sheets were skipped.", "Se omitieron las hojas XLSB que no son hojas de cálculo."),
    (
        "{count} items in this file were handled differently. First: {first}",
        "{count} elementos de este archivo se gestionaron de otra manera. Primer aviso: {first}",
    ),
    (
        "Some comments or drawing objects in .xls files could not be read and were skipped.",
        "Algunos comentarios u objetos de dibujo de los archivos .xls no se pudieron leer y se omitieron.",
    ),
    ("Charts in .xls files are not imported yet.", "Los gráficos de los archivos .xls todavía no se importan."),
    ("Some pictures in .xls files were skipped.", "Algunas imágenes de los archivos .xls se omitieron."),
    ("Some conditional formatting in .xls files was not imported.", "Parte del formato condicional de los archivos .xls no se importó."),
    (
        "Some data validation rules in .xls files could not be read and were skipped.",
        "Algunas reglas de validación de datos de los archivos .xls no se pudieron leer y se omitieron.",
    ),
    (
        "Some data validation records in .xls files were ignored, as Excel ignores them: they have no DVal record before them, or come after the number of rules it gives.",
        "Algunos registros de validación de datos de los archivos .xls se ignoraron, como hace Excel: no tienen un registro DVal antes de ellos, o aparecen después del número de reglas que indica.",
    ),
    (
        "Some formulas use syntax GridCraft can't parse yet; their saved results were kept as values.",
        "Algunas fórmulas usan una sintaxis que GridCraft todavía no puede interpretar; sus resultados guardados se conservaron como valores.",
    ),
    (
        "what-if data tables are not supported; kept their values",
        "Las tablas de datos de hipótesis (análisis de escenarios) no se admiten; se conservaron sus valores.",
    ),
    (
        "XLSB import: formatting, charts, images, macros and other features are not imported; dates, currency and percentages may display as numbers. Save a new .xlsx file; XLSB saving is not supported.",
        "Importación de un archivo XLSB: el formato, los gráficos, las imágenes, las macros y otras funciones no se importan; las fechas, las monedas y los porcentajes pueden mostrarse como números. Guarde un nuevo archivo .xlsx; no se admite guardar en XLSB.",
    ),
    (
        "XLSB: unresolved or non-workbook external links kept their cached values; their targets could not be preserved",
        "XLSB: los vínculos externos no resueltos o que no apuntan a un libro conservaron sus valores en caché; no se pudieron conservar sus destinos.",
    ),
    (
        "XLSB: formulas referencing unresolved external links were replaced with their cached values",
        "XLSB: las fórmulas que hacen referencia a vínculos externos no resueltos se reemplazaron por sus valores en caché.",
    ),
];

/// The import notices for a language that has them (see `IMPORT_FRENCH`).
fn import_notices(language: Language) -> Option<&'static [(&'static str, &'static str)]> {
    match language {
        Language::Fr => Some(IMPORT_FRENCH),
        Language::De => Some(IMPORT_GERMAN),
        Language::It => Some(IMPORT_ITALIAN),
        Language::Es => Some(IMPORT_SPANISH),
        _ => None,
    }
}

/// The status bar's words for a language that has them (see `STATUS_BAR_FRENCH`).
fn status_bar(language: Language) -> Option<&'static [(&'static str, &'static str)]> {
    match language {
        Language::Fr => Some(STATUS_BAR_FRENCH),
        Language::De => Some(STATUS_BAR_GERMAN),
        Language::It => Some(STATUS_BAR_ITALIAN),
        Language::Es => Some(STATUS_BAR_SPANISH),
        _ => None,
    }
}

/// Neoffice's table for a language other than English. The match is exhaustive: a language upstream adds
/// does not compile until it has its table.
fn table(language: Language) -> Option<&'static [(&'static str, &'static str)]> {
    match language {
        Language::En => None,
        Language::Fr => Some(FRENCH),
        Language::De => Some(GERMAN),
        Language::Es => Some(SPANISH),
        Language::PtBr => Some(PORTUGUESE),
        Language::Ru => Some(RUSSIAN),
        Language::Cs => Some(CZECH),
        Language::Ja => Some(JAPANESE),
        Language::Zh => Some(CHINESE),
        Language::Ko => Some(KOREAN),
        Language::Sr => Some(SERBIAN),
        Language::El => Some(GREEK),
        Language::Tr => Some(TURKISH),
        Language::Pl => Some(POLISH),
        Language::It => Some(ITALIAN),
        Language::Uk => Some(UKRAINIAN),
        Language::Vi => Some(VIETNAMESE),
        Language::Nl => Some(DUTCH),
        Language::Ro => Some(ROMANIAN),
    }
}

fn find(table: &'static [(&'static str, &'static str)], text: &str) -> Option<&'static str> {
    table.iter().find(|(english, _)| *english == text).map(|(_, translated)| *translated)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The `{placeholders}` of a string, in order.
    fn placeholders(text: &str) -> Vec<&str> {
        text.split('{').skip(1).filter_map(|rest| rest.split_once('}').map(|(name, _)| name)).collect()
    }

    /// Every table of ours, in the order of `Language::ALL`.
    fn tables() -> Vec<(Language, &'static [(&'static str, &'static str)])> {
        Language::ALL.into_iter().filter_map(|language| table(language).map(|table| (language, table))).collect()
    }

    #[test]
    fn every_french_string_keeps_the_placeholders_of_its_english() {
        for (english, french) in FRENCH {
            assert_eq!(placeholders(english), placeholders(french), "{english:?}");
            assert_eq!(french.trim(), *french, "stray whitespace in {french:?}");
            assert!(!french.contains("..."), "use … rather than three dots: {french:?}");
        }
    }

    #[test]
    fn every_language_has_every_string_with_its_placeholders() {
        assert_eq!(tables().len(), Language::ALL.len() - 1, "every language but English");
        let english: Vec<&str> = FRENCH.iter().map(|(english, _)| *english).collect();
        for (language, table) in tables() {
            assert_eq!(table.iter().map(|(english, _)| *english).collect::<Vec<_>>(), english, "{language:?}: the same strings, in the same order");
            for (english, translated) in table {
                assert!(!translated.is_empty(), "{language:?}: {english:?}");
                assert_eq!(placeholders(english), placeholders(translated), "{language:?}: {english:?}");
                assert_eq!(translated.trim(), *translated, "{language:?}: stray whitespace in {translated:?}");
                assert!(!translated.contains("..."), "{language:?}: use … rather than three dots: {translated:?}");
                assert!(!english.contains('…') || translated.contains('…'), "{language:?}: {english:?} keeps its …");
            }
        }
    }

    /// The four status bar tables: the same strings in the same order, placeholders kept, no English left, and each shown
    /// in its language unless the language's own catalog has the string (it wins, as for every string of ours).
    #[test]
    fn the_status_bar_says_its_words_in_french_german_italian_and_spanish() {
        let english: Vec<&str> = STATUS_BAR_FRENCH.iter().map(|(english, _)| *english).collect();
        type Catalog = fn(&str) -> Option<&'static str>;
        let catalogs: [(Language, Catalog); 4] = [
            (Language::Fr, super::super::fr::translate),
            (Language::De, super::super::de::translate),
            (Language::It, super::super::it::translate),
            (Language::Es, super::super::es::translate),
        ];
        for (language, catalog) in catalogs {
            let table = status_bar(language).unwrap_or_default();
            assert_eq!(table.iter().map(|(english, _)| *english).collect::<Vec<_>>(), english, "{language:?}");
            for (english, translated) in table {
                assert_eq!(placeholders(english), placeholders(translated), "{language:?}: {english:?}");
                assert_eq!(translated.trim(), *translated, "{language:?}: stray whitespace in {translated:?}");
                assert_ne!(translated, english, "{language:?}: {english:?} is not translated");
                assert_eq!(language.tr(english), catalog(english).unwrap_or(*translated), "{language:?}: {english:?}");
            }
        }
        assert_eq!(Language::Fr.tr("Sum: {value}"), "Somme : {value}");
        assert_eq!(Language::En.tr("Sum: {value}"), "Sum: {value}");
        assert_eq!(status_bar(Language::Ja), None, "other languages show upstream's English");
        assert_eq!(Language::Ja.tr("Count: {value}"), "Count: {value}");
    }

    // //// Neoffice — upstream's interface words the tester of 01.12 saw in English: the four tables have the same strings in the same
    // order with their placeholders, and each shows in its language unless the language's own catalog has the string.
    #[test]
    fn upstream_s_words_left_in_english_are_said_in_french_german_italian_and_spanish() {
        let english: Vec<&str> = INTERFACE_FRENCH.iter().map(|(english, _)| *english).collect();
        type Catalog = fn(&str) -> Option<&'static str>;
        let catalogs: [(Language, Catalog); 4] = [
            (Language::Fr, super::super::fr::translate),
            (Language::De, super::super::de::translate),
            (Language::It, super::super::it::translate),
            (Language::Es, super::super::es::translate),
        ];
        for (language, catalog) in catalogs {
            let table = interface(language).unwrap_or_default();
            assert_eq!(table.iter().map(|(english, _)| *english).collect::<Vec<_>>(), english, "{language:?}");
            for (english, translated) in table {
                assert_eq!(placeholders(english), placeholders(translated), "{language:?}: {english:?}");
                assert_eq!(translated.trim(), *translated, "{language:?}: stray whitespace in {translated:?}");
                assert!(!translated.contains('|') && !translated.contains("..."), "{language:?}: {translated:?}");
                assert_eq!(english.ends_with('…'), translated.ends_with('…'), "{language:?}: the ellipsis of {english:?}");
                let shown = catalog(english).unwrap_or(*translated);
                let shown = if english.contains('|') { shown.rsplit_once('|').map_or(shown, |(_, label)| label) } else { shown };
                assert_eq!(language.tr(english), crate::brand::rebrand(shown), "{language:?}: {english:?}");
            }
        }
        assert_eq!(Language::Fr.tr("Insert…"), "Insérer…");
        assert_eq!(Language::Fr.tr("(Select All)"), "(Sélectionner tout)");
        assert_eq!(Language::Fr.tr("Options|Editing"), "Options d'édition");
        assert_eq!(Language::Fr.tr("Cancel"), "Annuler");
        assert_eq!(Language::Fr.tr_fill("'{file}' is protected.", &[("file", "Budget.xlsx")]), "« Budget.xlsx » est protégé.");
        assert_eq!(Language::En.tr("(Select All)"), "(Select All)");
        assert_eq!(interface(Language::Ja), None, "other languages show upstream's English");
    }

    // //// Neoffice — the import notices: the formats crate's own words, the same in every table, translated paragraph by paragraph.
    #[test]
    fn the_import_notices_are_the_formats_crate_s_own_words_in_every_table() {
        // and the info bar's sentence that counts them (app/files.rs, MORE_NOTICES)
        let sources = [
            include_str!("../../../xlsx/src/xls.rs"),
            include_str!("../../../xlsx/src/xlsb.rs"),
            include_str!("../../../xlsx/src/ods.rs"),
            include_str!("../app/files.rs"),
        ];
        let english: Vec<&str> = IMPORT_FRENCH.iter().map(|(english, _)| *english).collect();
        for notice in &english {
            assert!(sources.iter().any(|source| source.contains(&format!("\"{notice}\""))), "{notice:?} is no longer a notice of the formats crate");
        }
        for language in [Language::Fr, Language::De, Language::It, Language::Es] {
            let table = import_notices(language).expect("a table");
            assert_eq!(table.iter().map(|(english, _)| *english).collect::<Vec<_>>(), english, "{language:?}: the same strings, in the same order");
            for (english, translated) in table {
                assert_ne!(english, translated, "{language:?}: {english:?} is not translated");
                assert_eq!(translated.trim(), *translated, "stray whitespace in {translated:?}");
                assert!(!translated.contains("..."), "use … rather than three dots: {translated:?}");
            }
        }
    }

    #[test]
    fn every_static_notice_of_the_importers_has_its_translations() {
        // The other way round: a notice the formats crate gains (`.warn("…")`) is in the tables, or listed here as one that
        // is formatted with its values and cannot be a key.
        const FORMATTED: [&str; 0] = [];
        let sources = [include_str!("../../../xlsx/src/xls.rs"), include_str!("../../../xlsx/src/xlsb.rs"), include_str!("../../../xlsx/src/ods.rs")];
        // Since v0.20.0 the .xls reader (craft-xls) reports its findings as values, which `xls.rs`'s `warning` words as
        // `=> "…".into()`: those are notices too.
        for source in sources {
            for opening in ["warn(\"", "=> \""] {
                let closing = if opening == "warn(\"" { "\")" } else { "\".into()" };
                for (_, rest) in source.match_indices(opening).map(|(at, _)| source.split_at(at + opening.len())) {
                    let Some((notice, _)) = rest.split_once(closing) else { continue };
                    if notice.contains('"') {
                        continue;
                    }
                    assert!(
                        IMPORT_FRENCH.iter().any(|(english, _)| *english == notice) || FORMATTED.contains(&notice),
                        "{notice:?} has no translation"
                    );
                }
            }
        }
    }

    #[test]
    fn an_import_s_notices_are_said_in_french_one_by_one() {
        let overview = IMPORT_FRENCH[0].0;
        let comments = "Charts in .xls files are not imported yet.";
        let joined = format!("{overview}\n\n{comments}\n\nA notice nobody translated.");
        let said = Language::Fr.tr_paragraphs(&joined);
        let paragraphs: Vec<&str> = said.split("\n\n").collect();
        assert_eq!(paragraphs.len(), 3);
        assert!(paragraphs[0].starts_with("Importé d'un classeur Excel 97-2003 (.xls)"), "{said}");
        assert_ne!(paragraphs[1], comments);
        assert_eq!(paragraphs[2], "A notice nobody translated.");
        assert_eq!(Language::En.tr_paragraphs(&joined), joined);
    }

    #[test]
    fn the_info_bar_says_an_import_s_notices_in_french() {
        let mut session = gridcraft_engine::Session::default();
        session.new_workbook();
        let mut app = crate::SheetApp::new(session, Default::default());
        app.ui.language = Language::Fr;
        let overview = IMPORT_FRENCH[0].0;
        app.show_open_warnings(&serde_json::json!({"warnings": [overview]}));
        let one = app.notice.as_ref().map(|n| n.text.clone()).unwrap_or_default();
        assert!(one.starts_with("Importé d'un classeur Excel 97-2003 (.xls)"), "{one}");
        app.show_open_warnings(&serde_json::json!({"warnings": [overview, "Charts in .xls files are not imported yet."]}));
        let two = app.notice.as_ref().map(|n| n.text.clone()).unwrap_or_default();
        assert!(two.starts_with("2 ") && two.contains("Importé d'un classeur") && !two.contains("handled differently"), "{two}");
        // English reads as upstream's sentence did
        app.ui.language = Language::En;
        app.show_open_warnings(&serde_json::json!({"warnings": [overview, "Charts in .xls files are not imported yet."]}));
        let english = app.notice.as_ref().map(|n| n.text.clone()).unwrap_or_default();
        assert_eq!(english, format!("2 items in this file were handled differently. First: {overview}"));
    }

    #[test]
    fn the_english_strings_are_listed_once() {
        let mut seen = std::collections::HashSet::new();
        for (english, _) in FRENCH {
            assert!(seen.insert(*english), "{english:?} is listed twice");
        }
    }

    /// Upstream fixed the French of v0.6.1 in c59e942 (in v0.7.0): the entries our table of fixes replaced until the
    /// v0.10.0 merge read right in its catalog now.
    #[test]
    fn upstream_s_french_has_the_values_our_fixes_gave() {
        assert_eq!(Language::Fr.tr("Hide Detail"), "Masquer le détail");
        assert_eq!(Language::Fr.tr("Previous Comment"), "Commentaire précédent");
        assert_eq!(Language::Fr.tr("Insert Copied Cells"), "Insérer les cellules copiées");
    }

    /// A `context|label` key shows its label alone, translated or not. Our table of fixes of v0.6.1's French
    /// (dropped at the v0.10.0 merge) wrote three with their context, and File › Options read "Options|Général".
    #[test]
    fn a_key_s_context_never_shows() {
        assert_eq!(Language::Fr.tr("Options|General"), "Général");
        assert_eq!(Language::Fr.tr("Options|Save"), "Enregistrer");
        assert_eq!(Language::Fr.tr("Sheet Options|View"), "Affichage");
        // Upstream's Japanese catalog is the reference every language translates (`ja::CORE` and `ja::DIALOGS` since v0.11).
        let keys = super::super::ja::CORE.iter().chain(super::super::ja::DIALOGS).chain(FRENCH).map(|(english, _)| *english);
        for key in keys.filter(|key| key.contains('|')) {
            for language in Language::ALL {
                assert!(!language.tr(key).contains('|'), "{language:?}: {key:?} reads {:?}", language.tr(key));
            }
        }
    }

    #[test]
    fn every_language_says_them_and_english_keeps_them() {
        let refusal = "Couldn't save {name}: {error}";
        assert_eq!(Language::Fr.tr(refusal), "Impossible d'enregistrer {name} : {error}");
        assert_eq!(Language::En.tr(refusal), refusal);
        for (language, table) in tables() {
            for (english, translated) in table {
                assert_eq!(language.tr(english), *translated, "{language:?}: {english:?}");
            }
        }
        assert_eq!(Language::De.tr("New conversation"), find(GERMAN, "New conversation").unwrap_or_default());
        assert_eq!(added(Language::Fr, "A string upstream has"), None);
        assert_eq!(added(Language::Ja, "A string upstream has"), None);
        // A string of upstream's catalogs is theirs: "Close" is not in our tables.
        assert_eq!(added(Language::De, "Close"), None);
        assert_eq!(Language::De.tr("Close"), "Schließen");
    }
}
