# News

## 0.7.0

**English**

- **IR compare and output compare are downloads now**: two programs of their own, in one file for each system. They
  used to need building from source. Both open files with a button.
- **Output compare** is new: what each AIRD OUTPUT SELECT does to the sound, up to eight curves over one another, for
  any amp type. See [Output compare](https://github.com/cp1975-byte/boss-gt1000-editor-redux/blob/main/README.md#output-compare-a-separate-program).
- **Corrected**: the output mode charts were up to 3.4 dB off, mostly above 2 kHz.

The files whose names have `tools` in them are the two comparison programs; the others are the editor, which
hasn't changed since 0.6.0.

**Português**

- **O IR compare e o output compare já se descarregam**: são dois programas à parte, num só ficheiro para cada
  sistema. Antes era preciso compilá-los. Ambos abrem ficheiros com um botão.
- O **output compare** é novo: o que cada AIRD OUTPUT SELECT faz ao som, até oito curvas umas sobre as outras, com
  qualquer tipo de amp. Veja [Output compare](https://github.com/cp1975-byte/boss-gt1000-editor-redux/blob/main/README.pt.md#output-compare-programa-à-parte).
- **Corrigido**: os gráficos dos modos de saída erravam até 3.4 dB, sobretudo acima dos 2 kHz.

Os ficheiros com `tools` no nome são os dois programas de comparação; os outros são o editor, que não mudou desde
a 0.6.0.

## 0.6.0

**English**

- **Up to 20 ms**, a new IR conversion, closer to the real IR than *Closer* with three real cabinets: the mean
  difference went from 0.87 to 0.77 dB, 0.96 to 0.83 dB and 0.79 to 0.69 dB.
  - The echoes reach 20 ms instead of 10.4 ms, so more of the cabinet and the room is kept.
  - It goes by what is heard: each pitch counts for as much as it matters in the sound.
  - It takes IRs of any length and sample rate.
- **All five conversions in one window** on Windows and Mac, each with a line that explains it.
- **Output modes, drawn as curves**: what each AIRD OUTPUT SELECT does to the sound. See
  [docs/output-modes.md](https://github.com/cp1975-byte/boss-gt1000-editor-redux/blob/main/docs/output-modes.md).

These differences are worked out, not measured on a unit. An earlier build of this conversion was loaded on a
GT-1000 and reported to work, by ear. Whether the unit plays echoes after 11.5 ms, where its own cabinets stop,
hasn't been measured: start with the volume low.

**Português**

- **Up to 20 ms** (até 20 ms), uma conversão de IR nova, mais próxima do IR real do que a *Closer* com três colunas
  reais: a diferença média desceu de 0.87 para 0.77 dB, de 0.96 para 0.83 dB e de 0.79 para 0.69 dB.
  - Os ecos chegam aos 20 ms em vez de 10.4 ms, por isso guarda mais da coluna e da sala.
  - Guia-se pelo que se ouve: cada frequência conta pelo peso que tem no som.
  - Aceita IRs de qualquer duração e sample rate.
- **As cinco conversões numa só janela** em Windows e Mac, cada uma com uma linha a explicá-la.
- **Os modos de saída em curvas**: o que cada AIRD OUTPUT SELECT faz ao som. Veja
  [docs/output-modes.md](https://github.com/cp1975-byte/boss-gt1000-editor-redux/blob/main/docs/output-modes.md#português).

Estas diferenças são calculadas, não medidas numa pedaleira. Uma versão anterior desta conversão foi carregada numa
GT-1000 e, de ouvido, funciona. Ainda não se mediu se a pedaleira toca ecos depois dos 11.5 ms, onde param as suas
próprias colunas: comece com o volume baixo.

## 0.5.1

**English**

- **Closer 0.4** takes the place of *Experimental*: the *Closer* of the first versions (up to 0.4.0), which
  searches inside the original's filters. *Closer* still starts from the same search *Experimental* did.
- Conversion is about twice as fast for *Closer* and *Keep the silence*, with the same result to the last bit
  (checked on five IRs): the search adds up all echo places together and doesn't redo settings already tried.

**Português**

- A **Closer 0.4** fica no lugar da *Experimental*: a *Closer* das primeiras versões (até à 0.4.0), que procura
  dentro dos filtros do original. A *Closer* continua a partir da mesma procura que a *Experimental* fazia.
- A conversão fica cerca de duas vezes mais rápida na *Closer* e na *Keep the silence*, com o mesmo resultado
  até ao último algarismo (verificado com cinco IRs): a procura soma todos os lugares de eco de uma vez e não
  repete ajustes já experimentados.

## 0.5.0

**English**

- **Closer** is now the closest conversion. It goes on from *Experimental*: each echo moves to the sample that
  fits best, as in the unit's own cabinets (13437 of their 31042 echoes in firmware 4.02 aren't on a multiple
  of 7), and the levels are tuned again; big differences count less, so a few deep notches don't pull the rest
  away. If the result isn't closer, it sends what *Experimental* found. With four real IRs: 0.95 to 0.69 dB and
  0.88 to 0.79 dB from the IR (60 Hz-10 kHz, mean), the other two unchanged. It takes a few seconds more than
  *Experimental*. Nobody has listened to it on a GT-1000 yet: turn the volume down first.
- Earlier results remembered by the closer ways are searched again once.
- New separate program, **ir-compare**: the IR next to what the GT-1000 would play with each conversion, and
  how loud that is next to the unit's own cabinets, read from the firmware file you have
  (`cargo run --release --features compare --bin ir-compare`).

**Português**

- A **Closer** passa a ser a conversão mais fiel. Continua a partir da *Experimental*: cada eco passa para a
  amostra onde encaixa melhor, como nas colunas da própria pedaleira (13437 dos seus 31042 ecos no firmware
  4.02 não estão num múltiplo de 7), e os níveis são afinados outra vez; diferenças grandes contam menos, para
  que alguns buracos fundos não estraguem o resto. Se o resultado não ficar mais fiel, envia o que a
  *Experimental* encontrou. Com quatro IRs reais: de 0.95 para 0.69 dB e de 0.88 para 0.79 dB do IR (60 Hz-10
  kHz, média), os outros dois iguais. Demora uns segundos mais que a *Experimental*. Ainda ninguém a ouviu numa
  GT-1000: baixe primeiro o volume.
- Os resultados que as maneiras mais fiéis tinham guardado são procurados outra vez, uma vez.
- Novo programa à parte, **ir-compare**: o IR ao lado do que a GT-1000 tocaria com cada conversão, e quão alto
  isso fica ao lado das colunas da própria pedaleira, lidas do ficheiro de firmware que tiver.

**Español**

- **Closer** pasa a ser la conversión más fiel. Sigue a partir de *Experimental*: cada eco pasa a la muestra
  donde encaja mejor, como en los altavoces de la propia pedalera (13437 de sus 31042 ecos en el firmware 4.02
  no están en un múltiplo de 7), y los niveles se ajustan de nuevo; las diferencias grandes cuentan menos, para
  que unos pocos huecos profundos no estropeen el resto. Si el resultado no queda más fiel, envía lo que
  encontró *Experimental*. Con cuatro IR reales: de 0.95 a 0.69 dB y de 0.88 a 0.79 dB del IR (60 Hz-10 kHz,
  media), los otros dos iguales. Tarda unos segundos más que *Experimental*. Nadie la ha escuchado aún en una
  GT-1000: baje antes el volumen.
- Los resultados que guardaban las maneras más fieles se buscan otra vez, una vez.
- Nuevo programa aparte, **ir-compare**: el IR junto a lo que la GT-1000 tocaría con cada conversión, y lo
  alto que queda junto a los altavoces de la propia pedalera, leídos del archivo de firmware que tenga.

**Français**

- **Closer** devient la conversion la plus fidèle. Elle repart d'*Experimental* : chaque écho passe à
  l'échantillon où il va le mieux, comme dans les baffles de la GT-1000 elle-même (13437 de leurs 31042 échos
  dans le firmware 4.02 ne sont pas sur un multiple de 7), et les niveaux sont réglés à nouveau ; les grands
  écarts comptent moins, pour que quelques creux profonds ne gâchent pas le reste. Si le résultat n'est pas
  plus fidèle, elle envoie ce qu'*Experimental* a trouvé. Avec quatre IR réels : de 0.95 à 0.69 dB et de 0.88 à
  0.79 dB de l'IR (60 Hz-10 kHz, moyenne), les deux autres inchangés. Elle prend quelques secondes de plus
  qu'*Experimental*. Personne ne l'a encore écoutée sur une GT-1000 : baissez d'abord le volume.
- Les résultats gardés par les façons les plus fidèles sont cherchés à nouveau, une fois.
- Nouveau programme à part, **ir-compare** : l'IR à côté de ce que la GT-1000 jouerait avec chaque conversion,
  et son volume à côté des baffles de la GT-1000 elle-même, lus dans votre fichier de firmware.

## 0.4.0

**English**

- New name: **Boss GT-1000 Editor Redux** (it was Estúdio GT). Settings, the block library and the Linux
  package move to the new name by themselves.
- The editor no longer has to be installed: the program also opens the `.zip` as it comes from the BOSS site, or
  the installer inside it, and finds the `.zip` in your Downloads folder by itself. No Windows or Wine needed.

**Português**

- Novo nome: **Boss GT-1000 Editor Redux** (era Estúdio GT). As definições, a biblioteca de blocos e o pacote
  de Linux passam para o novo nome sozinhos.
- O editor já não tem de estar instalado: o programa também abre o `.zip` tal como vem do site da BOSS, ou o
  instalador que está dentro dele, e encontra sozinho o `.zip` na pasta Transferências. Não é preciso Windows nem
  Wine.

**Español**

- Nuevo nombre: **Boss GT-1000 Editor Redux** (era Estúdio GT). Los ajustes, la biblioteca de bloques y el
  paquete de Linux pasan solos al nuevo nombre.
- El editor ya no tiene que estar instalado: el programa también abre el `.zip` tal como viene de la web de BOSS,
  o el instalador que lleva dentro, y encuentra solo el `.zip` en la carpeta Descargas. Sin Windows ni Wine.

**Français**

- Nouveau nom : **Boss GT-1000 Editor Redux** (c'était Estúdio GT). Les réglages, la bibliothèque de blocs et
  le paquet Linux passent tout seuls au nouveau nom.
- L'éditeur n'a plus besoin d'être installé : le programme ouvre aussi le `.zip` tel qu'il vient du site de BOSS,
  ou l'installateur qu'il contient, et trouve tout seul le `.zip` dans le dossier Téléchargements. Ni Windows ni
  Wine.

## 0.3.0

**English**

- New block library: the **LIBRARY** button on each block's page saves the settings of that block alone, to load
  into the same kind of block in any patch.
- 163 ready-made blocks come with it, only with effects the GT-1000 has. 66 of them, under *LIKE REAL UNITS*, aim
  at well-known pedals and racks: the Dimension chorus, the Rockman, tape and drum echoes, classic overdrives and
  fuzzes, phasers, flangers... Many were guided by the Fractal blocks Leon Todd shares.
- New IR conversion *Keep the silence*: like *Experimental*, but a RAW IR keeps the silence at its start (up to
  5 ms), to blend two IRs from the same session in the unit. The other conversions haven't changed.
- None of this has been heard on a GT-1000 yet: start with the volume low, and back up your unit before writing
  to it.

**Português**

- Nova biblioteca de blocos: o botão **LIBRARY** na página de cada bloco guarda as definições só desse bloco, para
  as carregar no mesmo tipo de bloco de qualquer patch.
- Traz 163 blocos prontos, só com efeitos que a GT-1000 tem. 66 deles, em *LIKE REAL UNITS*, procuram o som de
  pedais e racks conhecidos: o chorus Dimension, o Rockman, ecos de fita e de tambor, overdrives e fuzzes
  clássicos, phasers, flangers... Muitos foram orientados pelos blocos para Fractal que Leon Todd partilha.
- Nova conversão de IR *Keep the silence*: como a *Experimental*, mas um IR RAW mantém o silêncio do início (até
  5 ms), para misturar na pedaleira dois IRs da mesma sessão. As outras conversões não mudaram.
- Nada disto foi ainda ouvido numa GT-1000: comece com o volume baixo e faça uma cópia de segurança da pedaleira
  antes de gravar nela.

**Español**

- Nueva biblioteca de bloques: el botón **LIBRARY** en la página de cada bloque guarda los ajustes solo de ese
  bloque, para cargarlos en el mismo tipo de bloque de cualquier patch.
- Trae 163 bloques listos, solo con efectos que la GT-1000 tiene. 66 de ellos, en *LIKE REAL UNITS*, buscan el
  sonido de pedales y racks conocidos: el chorus Dimension, el Rockman, ecos de cinta y de tambor, overdrives y
  fuzzes clásicos, phasers, flangers... Muchos se guiaron por los bloques para Fractal que comparte Leon Todd.
- Nueva conversión de IR *Keep the silence*: como *Experimental*, pero un IR RAW mantiene el silencio del inicio
  (hasta 5 ms), para mezclar en la pedalera dos IR de la misma sesión. Las demás conversiones no han cambiado.
- Nada de esto se ha escuchado todavía en una GT-1000: empiece con el volumen bajo y haga una copia de seguridad
  de la pedalera antes de grabar en ella.

**Français**

- Nouvelle bibliothèque de blocs : le bouton **LIBRARY** sur la page de chaque bloc enregistre les réglages de ce
  seul bloc, pour les charger dans le même type de bloc de n'importe quel patch.
- Elle contient 163 blocs tout prêts, uniquement avec des effets que la GT-1000 a. 66 d'entre eux, sous *LIKE REAL
  UNITS*, visent des pédales et des racks connus : le chorus Dimension, le Rockman, des échos à bande et à tambour,
  des overdrives et fuzz classiques, des phasers, des flangers... Beaucoup ont été guidés par les blocs pour Fractal
  que partage Leon Todd.
- Nouvelle conversion d'IR *Keep the silence* : comme *Experimental*, mais un IR RAW garde le silence de son début
  (jusqu'à 5 ms), pour mélanger dans le pédalier deux IR de la même session. Les autres conversions n'ont pas
  changé.
- Rien de tout cela n'a encore été écouté sur une GT-1000 : commencez à bas volume, et sauvegardez votre pédalier
  avant d'y écrire.

## 0.2.1

**English**

- The GT-1000's firmware (4.02) was read. Of the seven filters the unit plays, the official editor always
  leaves three empty for your IRs; most of the unit's own cabinets use them (747 of 913). *Experimental* uses
  them too, and the program now says so. Both go through the same path in the unit.
- No conversion has changed: there's no need to convert your IRs again.

**Português**

- Foi lido o firmware da GT-1000 (4.02). Dos sete filtros que a pedaleira toca, o editor oficial deixa sempre
  três vazios nos seus IRs; a maioria das colunas da própria pedaleira usa-os (747 de 913). A *Experimental*
  também os usa, e o programa agora di-lo. Ambos seguem o mesmo caminho na pedaleira.
- Nenhuma conversão mudou: não precisa de converter os seus IRs outra vez.

**Español**

- Se leyó el firmware de la GT-1000 (4.02). De los siete filtros que reproduce la pedalera, el editor oficial
  deja siempre tres vacíos en sus IR; la mayoría de los altavoces de la propia pedalera los usa (747 de 913).
  *Experimental* también los usa, y el programa ahora lo dice. Ambos siguen el mismo camino en la pedalera.
- Ninguna conversión ha cambiado: no hace falta convertir de nuevo sus IR.

**Français**

- Le firmware de la GT-1000 (4.02) a été lu. Sur les sept filtres que joue le pédalier, l'éditeur officiel en
  laisse toujours trois vides pour vos IR ; la plupart des baffles du pédalier lui-même les utilisent (747 sur
  913). *Experimental* les utilise aussi, et le programme le dit désormais. Les deux suivent le même chemin
  dans le pédalier.
- Aucune conversion n'a changé : inutile de convertir à nouveau vos IR.

## 0.2.0

**English**

- The same IR in RAW and in MPT now gives the same sound with *Closer*. Before, the treble could come out
  slightly different.
- *Closer* keeps its results: converting the same IR again takes less than a second.
- An IR that starts late no longer loses the end of its sound with *Closer*.
- New *Experimental* conversion, which uses three filters the official editor leaves empty. The gain is small,
  and it isn't known yet whether the GT-1000 plays them. Turn the volume down first, and load it into a slot
  you don't need.
- *Like the original* hasn't changed.

To hear the difference, convert your IRs again and load them into the unit.

**Português**

- O mesmo IR em RAW e em MPT dá agora o mesmo som com *Closer*. Antes, os agudos podiam sair ligeiramente
  diferentes.
- O *Closer* guarda os resultados: converter outra vez o mesmo IR demora menos de um segundo.
- Um IR que comece tarde já não perde o fim do som com *Closer*.
- Nova conversão *Experimental*, que usa três filtros que o editor oficial deixa vazios. O ganho é pequeno, e
  ainda não se sabe se a GT-1000 os toca. Baixe primeiro o volume e carregue-a num espaço de que não precise.
- A *Like the original* não mudou.

Para ouvir a diferença, converta outra vez os seus IRs e carregue-os na pedaleira.

**Español**

- El mismo IR en RAW y en MPT da ahora el mismo sonido con *Closer*. Antes, los agudos podían salir ligeramente
  diferentes.
- *Closer* guarda los resultados: volver a convertir el mismo IR tarda menos de un segundo.
- Un IR que empiece tarde ya no pierde el final del sonido con *Closer*.
- Nueva conversión *Experimental*, que usa tres filtros que el editor oficial deja vacíos. La mejora es pequeña,
  y aún no se sabe si la GT-1000 los reproduce. Baje antes el volumen y cárguela en un espacio que no necesite.
- *Like the original* no ha cambiado.

Para oír la diferencia, vuelva a convertir sus IR y cárguelos en la pedalera.

**Français**

- Le même IR en RAW et en MPT donne maintenant le même son avec *Closer*. Avant, les aigus pouvaient être
  légèrement différents.
- *Closer* garde ses résultats : reconvertir le même IR prend moins d'une seconde.
- Un IR qui commence tard ne perd plus la fin du son avec *Closer*.
- Nouvelle conversion *Experimental*, qui utilise trois filtres que l'éditeur officiel laisse vides. Le gain est
  faible, et on ne sait pas encore si la GT-1000 les joue. Baissez d'abord le volume et chargez-la dans un
  emplacement dont vous n'avez pas besoin.
- *Like the original* n'a pas changé.

Pour entendre la différence, reconvertissez vos IR et chargez-les dans le pédalier.

## 0.1.0

First version, for Linux, Windows and Mac.
