open Aoc2025
open Core

module Solution : Aoc.Day = struct
  type input = (int * int * int) list

  let connections =
    Sys.getenv "CONNECTIONS" |> function
    | Some s -> Int.of_string s
    | None -> 1000

  let parse channel =
    let parse_line s =
      String.split s ~on:',' |> List.map ~f:Int.of_string |> function
      | [ x; y; z ] -> (x, y, z)
      | _ -> failwith "invalid line"
    in
    In_channel.input_lines channel |> List.map ~f:parse_line

  let closest_pairs input =
    List.mapi input ~f:Tuple2.create |> fun lst ->
    List.cartesian_product lst lst
    |> List.filter ~f:(fun ((i0, _), (i1, _)) -> i0 < i1)
    |> List.map ~f:(fun ((i0, p0), (i1, p1)) ->
        ( (i0, i1),
          Tuple3.map2 p0 p1 ~f:( - ) |> fun (dx, dy, dz) ->
          (dx * dx) + (dy * dy) + (dz * dz) ))
    |> List.sort ~compare:(fun (_, d0) (_, d1) -> compare d0 d1)
    |> List.map ~f:fst

  let merge_parents parents ~src ~dst =
    if src <> dst then
      Array.iteri parents ~f:(fun i v -> if v = dst then parents.(i) <- src)

  let part1 input =
    let init = Array.init (List.length input) ~f:Fn.id in
    closest_pairs input
    |> Fn.flip List.take connections
    |> List.fold ~init ~f:(fun parents (i0, i1) ->
        let src, dst = (parents.(i0), parents.(i1)) in
        merge_parents parents ~src ~dst;
        parents)
    |> Array.to_list
    |> List.sort_and_group ~compare
    |> List.map ~f:List.length
    |> List.sort ~compare:Int.descending
    |> Fn.flip List.take 3 |> List.fold ~init:1 ~f:( * ) |> Answer.of_int

  let part2 input =
    let init = (Array.init (List.length input) ~f:Fn.id, List.length input) in
    closest_pairs input
    |> List.fold_until ~init
         ~f:(fun (parents, count) (i0, i1) ->
           let src, dst = (parents.(i0), parents.(i1)) in
           let new_count = count - if src <> dst then 1 else 0 in
           merge_parents parents ~src ~dst;
           if new_count = 1 then Stop [ i0; i1 ]
           else Continue (parents, new_count))
         ~finish:(fun _ -> failwith "unreachable")
    |> List.map ~f:(List.nth_exn input)
    |> List.map ~f:Tuple3.get1 |> List.fold ~init:1 ~f:( * ) |> Answer.of_int
end

let () =
  let part =
    Sys.get_argv () |> Array.last |> function
    | "part1" -> Aoc.Part1
    | "part2" -> Aoc.Part2
    | _ -> Aoc.Both
  in
  Aoc.run ~part (module Solution) In_channel.stdin
