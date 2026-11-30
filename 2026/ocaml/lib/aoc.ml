module type Day = sig
  type input

  val parse : In_channel.t -> input
  val part1 : input -> Answer.t
  val part2 : input -> Answer.t
end

type part = Part1 | Part2 | Both

let report n solve =
  let start = Sys.time () in
  let answer = solve () |> Answer.to_string in
  let elapsed = Sys.time () -. start in
  Printf.printf "Part %d: %s\n%!" n answer;
  if Option.is_some (Sys.getenv_opt "AOC_TIME") then
    Printf.eprintf "  (%.3fms)\n%!" (elapsed *. 1000.)

let run ?(part = Both) (module D : Day) channel =
  let input = D.parse channel in
  if part <> Part2 then report 1 (fun () -> D.part1 input);
  if part <> Part1 then report 2 (fun () -> D.part2 input)

(* Pass [part1] or [part2] as the argument to run only that part. Set
   [AOC_TIME] to print each part's elapsed time to stderr. *)
let main day =
  let part =
    match Sys.argv with
    | [| _; "part1" |] -> Part1
    | [| _; "part2" |] -> Part2
    | _ -> Both
  in
  run ~part day In_channel.stdin
