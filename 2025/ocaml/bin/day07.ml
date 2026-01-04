open Aoc2025
open Core

module Solution : Aoc.Day = struct
  type input = int * bool array list

  let parse channel =
    let lines = In_channel.input_lines channel in
    let start = List.hd_exn lines |> Fn.flip String.index_exn 'S' in
    let f s = String.to_array s |> Array.map ~f:(Char.( = ) '^') in
    (start, List.map lines ~f)

  let count_splittings_and_beams input =
    let beams =
      snd input |> List.hd_exn |> Array.length
      |> Array.init ~f:(fun i -> if i = fst input then 1 else 0)
    in
    let step curr row =
      let next = Array.copy curr in
      Array.iteri row ~f:(fun i b ->
          if b then (
            next.(i - 1) <- next.(i - 1) + curr.(i);
            next.(i + 1) <- next.(i + 1) + curr.(i);
            next.(i) <- 0));
      (next, Array.counti curr ~f:(fun i v -> row.(i) && v > 0))
    in
    snd input |> List.fold_map ~init:beams ~f:step

  let part1 input =
    count_splittings_and_beams input
    |> snd
    |> List.sum (module Int) ~f:Fn.id
    |> Answer.of_int

  let part2 input =
    count_splittings_and_beams input
    |> fst
    |> Array.sum (module Int) ~f:Fn.id
    |> Answer.of_int
end

let () =
  let part =
    Sys.get_argv () |> Array.last |> function
    | "part1" -> Aoc.Part1
    | "part2" -> Aoc.Part2
    | _ -> Aoc.Both
  in
  Aoc.run ~part (module Solution) In_channel.stdin
