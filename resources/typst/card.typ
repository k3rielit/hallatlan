// Card text only ever arrives through sys.inputs, so it is never parsed as Typst markup.
#let um(value) = value * 0.001mm

#let bleed = 3mm
#let label-inset = 3mm

#let alignments = (
  left: left, center: center, right: right,
  top: top, middle: horizon, bottom: bottom,
)

// Shrinks the text until it fits its box. Text that never fits is reported through a labelled metadata element.
#let fitted(body, face, index) = context {
  let width = um(face.text_width)
  let height = um(face.text_height)
  let smallest = face.min_size * 0.1pt
  let sized(size) = text(size: size, body)

  let words = body.split()
  let widest = calc.max(0.1pt, ..words.map(word => measure(text(size: 10pt, word)).width))
  let size = calc.min(face.max_size * 0.1pt, 10pt * (width / widest))

  while size >= smallest and measure(block(width: width, sized(size))).height > height {
    size -= 0.5pt
  }

  if size < smallest {
    [#metadata(index) <does-not-fit>]
    size = smallest
  }

  block(width: width, height: height, align(alignments.at(face.align) + alignments.at(face.vertical_align), sized(size)))
}

// One side of a card including its full bleed, with the cut line `bleed` inside every edge.
#let card-face(face, width, height, body, label, index) = {
  set text(font: "Fira Sans", weight: face.weight, lang: "hu", hyphenate: false, fill: rgb(face.text_color))
  set par(leading: 0.55em, justify: false)

  block(width: width + 2 * bleed, height: height + 2 * bleed, fill: rgb(face.background), {
    if face.artwork != none {
      place(top + left, image(face.artwork, width: 100%, height: 100%, fit: "cover"))
    }

    place(top + left, dx: bleed + um(face.text_x), dy: bleed + um(face.text_y), fitted(body, face, index))

    if label != none {
      place(bottom + right, dx: -bleed - label-inset, dy: -bleed - label-inset, text(size: 9pt, label))
    }
  })
}
