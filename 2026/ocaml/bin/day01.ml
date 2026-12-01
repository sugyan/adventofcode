open Aoc2026
open Base

module Day01 : Aoc.Day = struct
  type input = int list

  let parse channel =
    In_channel.input_lines channel |> List.map ~f:Int.of_string

  let product_of_top_three input ~compare =
    List.dedup_and_sort input ~compare:Int.compare
    |> List.map ~f:(fun id -> (List.count input ~f:(( = ) id), id))
    |> List.sort ~compare |> Fn.flip List.take 3 |> List.map ~f:snd
    |> List.fold ~init:1 ~f:( * ) |> Answer.of_int

  let part1 input = product_of_top_three input ~compare:Poly.descending
  let part2 input = product_of_top_three input ~compare:Poly.ascending
end

let () = Aoc.main (module Day01)
