#import sys: inputs
#import "card.typ": bleed, card-face, um

#let width = um(inputs.card_width)
#let height = um(inputs.card_height)
#let radius = um(inputs.corner_radius)

#set page(width: width + 2 * bleed, height: height + 2 * bleed, margin: 0pt)

#place(top + left, card-face(inputs.face, width, height, inputs.text, none, 0))

// A frame as wide as the bleed, half transparent.
#place(top + left, rect(width: 100%, height: 100%, stroke: (paint: white.transparentize(35%), thickness: 2 * bleed)))
#place(top + left, dx: bleed, dy: bleed, rect(
  width: width,
  height: height,
  radius: radius,
  stroke: if inputs.outlined { 0.2mm + black } else { (paint: luma(45%), thickness: 0.15mm, dash: "dashed") },
))
