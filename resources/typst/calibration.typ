#import sys: inputs
#import "card.typ": um

#let hairline = 0.1mm + black
#let sheet-width = um(inputs.sheet_width)
#let sheet-height = um(inputs.sheet_height)

#set text(font: "Fira Sans", size: 9pt, lang: "hu")
#set page(width: sheet-width, height: sheet-height, margin: 0pt)

#let segment(x1, y1, x2, y2, stroke: hairline) = place(top + left, line(
  start: (x1, y1),
  end: (x2, y2),
  stroke: stroke,
))

// Content centred on a point.
#let centred(x, y, body) = place(top + left, dx: x - 40mm, dy: y - 5mm, box(
  width: 80mm,
  height: 10mm,
  align(center + horizon, body),
))

#let crosshair(x, y) = {
  segment(x - 8mm, y, x + 8mm, y)
  segment(x, y - 8mm, x, y + 8mm)
}

#let scale(x, y) = {
  segment(x - 5mm, y, x + 5mm, y)
  segment(x, y - 5mm, x, y + 5mm)

  for step in range(-5, 6) {
    let offset = step * 1mm
    let tick = if calc.rem(step, 5) == 0 { 1.2mm } else { 0.6mm }
    segment(x + offset, y - tick, x + offset, y + tick)
    segment(x - tick, y + offset, x + tick, y + offset)
  }

  set text(size: 6pt)
  centred(x - 7mm, y, [−5])
  centred(x + 7mm, y, [+5])
  centred(x, y - 7mm, [−5])
  centred(x, y + 7mm, [+5])
}

#let rulers = {
  let (x, y) = (sheet-width / 2 - 50mm, sheet-height * 0.3)
  segment(x, y, x + 100mm, y)
  for step in range(0, 101) {
    let tick = if calc.rem(step, 10) == 0 { 3mm } else if calc.rem(step, 5) == 0 { 2mm } else { 1mm }
    segment(x + step * 1mm, y, x + step * 1mm, y - tick)
  }
  centred(x + 50mm, y + 4mm, [100 mm])

  let (x, y) = (sheet-width * 0.3 - 20mm, sheet-height / 2 - 50mm)
  segment(x, y, x, y + 100mm)
  for step in range(0, 101) {
    let tick = if calc.rem(step, 10) == 0 { 3mm } else if calc.rem(step, 5) == 0 { 2mm } else { 1mm }
    segment(x, y + step * 1mm, x - tick, y + step * 1mm)
  }
  place(top + left, dx: x + 2mm, dy: y + 48.5mm, [100 mm])
}

#let front = {
  place(top + left, dx: sheet-width / 2 - 3mm, dy: 10mm, polygon(fill: black, (0mm, 6mm), (3mm, 0mm), (6mm, 6mm)))
  centred(sheet-width / 2, 20mm, [*ELŐLAP*, a nyíl a lap tetejét jelöli])
  rulers

  for point in inputs.points {
    crosshair(um(point.front_x), um(point.front_y))
  }

  centred(sheet-width / 2, sheet-height - 40mm, text(inputs.profile))
}

#let back = {
  centred(sheet-width / 2, 20mm, [*HÁTLAP*, ezt az oldalt fordítsd magad felé])

  for point in inputs.points {
    scale(um(point.back_x), um(point.back_y))
  }

  centred(sheet-width / 2, sheet-height * 0.3, align(center)[
    Olvasd le, hol az előlap keresztje a középső skálán. \
    x: jobbra nő, y: lefelé nő
  ])
  centred(sheet-width / 2, sheet-height - 40mm, align(center)[
    #text(inputs.profile) \
    jelenlegi eltolás: x = #text(inputs.offset_x) mm, y = #text(inputs.offset_y) mm
  ])
}

#if inputs.fronts { front }
#if inputs.fronts and inputs.backs { pagebreak() }
#if inputs.backs { back }
