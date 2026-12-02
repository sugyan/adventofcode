open Aoc2026
open Base

module Solution : Aoc.Day = struct
  type input = int list

  let parse channel =
    In_channel.input_lines channel |> List.map ~f:Int.of_string

  let product_of_top_three input ~compare =
    List.sort_and_group input ~compare:Int.compare
    |> List.sort ~compare:(Comparable.lift compare ~f:List.length)
    |> List.map ~f:List.hd_exn |> Fn.flip List.take 3
    |> List.fold ~init:1 ~f:( * ) |> Answer.of_int

  let part1 input = product_of_top_three input ~compare:Poly.descending
  let part2 input = product_of_top_three input ~compare:Poly.ascending
end

let () = Aoc.main (module Solution)
