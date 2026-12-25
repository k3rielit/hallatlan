// Places items at positions computed in Rust. No geometry is decided here.
#import sys: inputs
#import "card.typ": bleed, card-face, um

#let guide-stroke = 0.1mm + luma(40%)

// The outer block keeps the narrower clipping block from moving the centre of rotation.
#let turned(content, width, height) = block(
  width: width + 2 * bleed,
  height: height + 2 * bleed,
  rotate(180deg, content),
)

#let placed-card(item) = {
  let (left, top, right, bottom) = item.bleed.map(um)
  let width = um(inputs.card_width)
  let height = um(inputs.card_height)
  let face = inputs.faces.at(item.side)
  let content = card-face(face, width, height, item.text, item.label, item.index)

  place(std.top + std.left, dx: um(item.x) - left, dy: um(item.y) - top, block(
    width: width + left + right,
    height: height + top + bottom,
    clip: true,
    place(std.top + std.left, dx: left - bleed, dy: top - bleed, if item.rotated { turned(content, width, height) } else { content }),
  ))
}

// Quarter circles showing where to round the corners of a cut card.
#let corner-guides(item, radius) = {
  let (width, height) = (um(inputs.card_width), um(inputs.card_height))
  let handle = radius * (1 - 0.5523)

  for (x, y, right, down) in ((0pt, 0pt, 1, 1), (width, 0pt, -1, 1), (0pt, height, 1, -1), (width, height, -1, -1)) {
    let at(dx, dy) = (um(item.x) + x + right * dx, um(item.y) + y + down * dy)

    place(std.top + std.left, curve(
      stroke: guide-stroke,
      curve.move(at(0pt, radius)),
      curve.cubic(at(0pt, handle), at(handle, 0pt), at(radius, 0pt)),
    ))
  }
}

#let outline-card(item) = place(std.top + std.left, dx: um(item.x), dy: um(item.y), rect(
  width: um(inputs.card_width),
  height: um(inputs.card_height),
  radius: um(inputs.corner_radius),
  stroke: 0.2mm + black,
))

#let sheet-content(sheet) = {
  for item in sheet.items {
    placed-card(item)
  }

  for item in sheet.items {
    if inputs.outlined {
      outline-card(item)
    } else if sheet.corner_guides {
      corner-guides(item, um(inputs.corner_radius))
    }
  }

  for (x1, y1, x2, y2) in sheet.lines {
    place(std.top + std.left, line(
      start: (um(x1), um(y1)),
      end: (um(x2), um(y2)),
      stroke: guide-stroke,
    ))
  }
}

// Every page is upright, so that printers feed and flip all of them alike and one calibration fits every layout.
#let (width, height) = (um(inputs.sheet_width), um(inputs.sheet_height))
#let landscape = width > height

#for sheet in inputs.pages {
  page(width: calc.min(width, height), height: calc.max(width, height), margin: 0pt, if landscape {
    place(std.top + std.left, dx: height, rotate(
      90deg,
      origin: std.top + std.left,
      block(width: width, height: height, sheet-content(sheet)),
    ))
  } else {
    sheet-content(sheet)
  })
}
