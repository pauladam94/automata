#import "@preview/fletcher:0.5.8": diagram, edge, node

#let automata-plugin = plugin("./automata.wasm")

#let a = automata-plugin.inverse(
  bytes((0,)),
  bytes((0, 0, 0)),
  bytes((2,)),
)

#array(a)

#let draw-automata(initials, transitions, finals) = {
  let i = ()
  let t = ()
  let f = ()
}

#draw-automata(
  (0,),
  (
    (0, "a", 5),
    (1, "b", 2),
  ),
  (2,),
)
