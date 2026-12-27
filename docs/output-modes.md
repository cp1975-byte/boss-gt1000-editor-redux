# What each AIRD OUTPUT SELECT does to the sound

[English](#english) · [Português](#português)

## English

Each curve is the correction that an output mode adds, compared with **RECORDING with SP TYPE OFF** (the dashed
line at 0 dB: no cabinet and no correction).

- **Line**: the mean over the ORIGINAL cabinets of the guitar amp types (15 cabinets).
- **Band**: from the 10th to the 90th percentile of those cabinets. Above 4 kHz it depends a lot on the amp type.
- Only the shape is compared: every curve is set to 0 dB on average from 250 Hz to 2 kHz.
- Modes with the same curve share a chart. The flattest come first.

To put any of them over one another, for any amp type, use
[output compare](../README.md#output-compare-a-separate-program).

### RETURN and POWER AMP IN

![Curves of the output modes for a RETURN or POWER AMP IN jack. Most stay within a few dB from 120 Hz to 4 kHz.](output-modes-return.svg)

### INPUT

![Curves of the output modes for a guitar INPUT jack. Most cut the treble, and several cut the bass; TUBE STACK 412 cuts the most.](output-modes-input.svg)

### How to read them

RECORDING with SP TYPE OFF is flat at the GT-1000's output, not at the speaker: the amp and its speaker still
colour the sound. The other modes aren't flat on purpose. They try to make the named amp's speaker sound like the
cabinet of the amp type chosen in the patch.

### Where this comes from

Worked out from system program 4.02, read without running it. **Not measured on a unit.**

- Added together: the seven filters, four resonances and 32 echoes of the mode's own cabinet record (see
  [MECHANICS.md](../MECHANICS.md)), the three filters the mode adds, and the two filters of the ORIGINAL cabinet.
- One check: with the JC-120 amp type, JC-120 RETURN comes out flat, 0.0 dB in every band, as it has to when the
  amp type and the real amp are the same.
- Corrected in 0.7.0: the first version of these charts read the resonances' numbers wrongly and was up to 3.4 dB
  off, mostly above 2 kHz.
- That SP TYPE OFF changes nothing else is read from the code, not measured. There may be other adjustments that
  weren't found, and the level of each mode isn't shown.
- Curves are smoothed by a third of an octave.
- Left out: LINE/PHONES (uses the simulated cabinet), USER 1 and USER 2 (their data isn't in the update file) and
  BASS AMP NO TWEETER (one of its filters couldn't be interpreted safely).

## Português

Cada curva é a correção que um modo de saída acrescenta, comparada com **RECORDING com SP TYPE OFF** (a linha
tracejada a 0 dB: sem coluna e sem correção). Os gráficos estão [acima](#return-and-power-amp-in).

- **Linha**: a média das colunas ORIGINAL dos amps de guitarra (15 colunas).
- **Faixa**: do percentil 10 ao 90 dessas colunas. Acima dos 4 kHz depende muito do tipo de amp.
- Só se compara a forma: cada curva está a 0 dB, em média, dos 250 Hz aos 2 kHz.
- Os modos com a mesma curva partilham o gráfico. Os mais planos vêm primeiro.

O RECORDING com SP TYPE OFF é plano à saída da GT-1000, não no altifalante: o amp e o altifalante continuam a dar
a sua cor. Os outros modos não são planos de propósito: tentam que o altifalante do amp indicado soe como a coluna
do tipo de amp escolhido no patch.

Para pôr quaisquer modos uns sobre os outros, com qualquer tipo de amp, use o
[output compare](../README.pt.md#output-compare-programa-à-parte).

Corrigido na 0.7.0: a primeira versão destes gráficos lia mal os números das ressonâncias e errava até 3.4 dB,
sobretudo acima dos 2 kHz.

Contas feitas a partir da versão 4.02 do sistema, lida sem a executar. **Ainda não foi medido numa pedaleira.**
Ficaram de fora LINE/PHONES, USER 1, USER 2 e BASS AMP NO TWEETER.
