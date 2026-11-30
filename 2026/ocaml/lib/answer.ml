type t = Int of int | String of string

let of_int n = Int n
let of_string s = String s
let to_string = function Int n -> string_of_int n | String s -> s
