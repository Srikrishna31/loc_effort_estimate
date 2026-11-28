module Modern.Format exposing
    ( date
    , dayNumber
    , days
    , decimal
    , int
    , monthLong
    , pct
    , signed
    )

{-| Display formatting for the modern report UI. All pure; no locale
lookups, so a report reads the same on every machine.
-}

import Round


{-| Thousands-separated integer: `125309` -> `"125,309"`.
-}
int : Int -> String
int n =
    let
        digits : String
        digits =
            String.fromInt (abs n)

        grouped : String
        grouped =
            groupThousands digits
    in
    if n < 0 then
        "−" ++ grouped

    else
        grouped


groupThousands : String -> String
groupThousands digits =
    if String.length digits <= 3 then
        digits

    else
        groupThousands (String.dropRight 3 digits) ++ "," ++ String.right 3 digits


{-| A float rounded to `places` decimals, with thousands separators:
`decimal 1 18297.24` -> `"18,297.2"`.
-}
decimal : Int -> Float -> String
decimal places x =
    let
        text : String
        text =
            Round.round places (abs x)

        ( whole, frac ) =
            case String.split "." text of
                [ w, f ] ->
                    ( w, "." ++ f )

                _ ->
                    ( text, "" )

        body : String
        body =
            groupThousands whole ++ frac
    in
    if x < 0 && String.any (\c -> c /= '0' && c /= '.' && c /= ',') body then
        "−" ++ body

    else
        body


dropZeroDecimal : String -> String
dropZeroDecimal s =
    if String.endsWith ".0" s then
        String.dropRight 2 s

    else
        s


{-| A share in `[0, 1]` as a percentage. Shares under 10% keep one
decimal so small slices don't all read as "0%" or "1%".
-}
pct : Float -> String
pct share =
    let
        p : Float
        p =
            share * 100
    in
    if p > 0 && p < 10 then
        dropZeroDecimal (Round.round 1 p) ++ "%"

    else
        String.fromInt (round p) ++ "%"


{-| An explicit `+`/`−` sign: `signed 4276` -> `"+4,276"`.
-}
signed : Int -> String
signed n =
    if n > 0 then
        "+" ++ int n

    else
        int n


{-| A duration in days: `"<1 d"`, `"14 d"`.
-}
days : Float -> String
days d =
    if d < 1 then
        "<1 d"

    else
        String.fromInt (round d) ++ " d"


monthNames : List String
monthNames =
    [ "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec" ]


{-| `"2026-11"` (or a full ISO timestamp) -> `"Nov"`.
-}
monthShort : String -> String
monthShort ym =
    String.slice 5 7 ym
        |> String.toInt
        |> Maybe.andThen (\m -> List.head (List.drop (m - 1) monthNames))
        |> Maybe.withDefault ym


{-| `"2026-11"` -> `"Nov 2026"`.
-}
monthLong : String -> String
monthLong ym =
    monthShort ym ++ " " ++ String.left 4 ym


{-| An ISO timestamp's calendar date: `"2026-11-18T11:25:05+00:00"` ->
`"18 Nov 2026"`.
-}
date : String -> String
date iso =
    case String.toInt (String.slice 8 10 iso) of
        Just d ->
            String.fromInt d ++ " " ++ monthLong iso

        Nothing ->
            if String.isEmpty iso then
                "—"

            else
                iso


{-| Fractional days since 1970-01-01 for an ISO-8601 UTC timestamp
(`YYYY-MM-DDTHH:MM:SS...`), for date differences such as cycle time.
The report's timestamps are all UTC (`+00:00`), so the offset is not
read. `Nothing` if the date part does not parse.
-}
dayNumber : String -> Maybe Float
dayNumber iso =
    let
        part : Int -> Int -> Maybe Int
        part from to =
            String.toInt (String.slice from to iso)
    in
    Maybe.map3
        (\y m d ->
            toFloat (daysFromCivil y m d)
                + (case ( part 11 13, part 14 16, part 17 19 ) of
                    ( Just h, Just minutes, Just s ) ->
                        toFloat (h * 3600 + minutes * 60 + s) / 86400

                    _ ->
                        0
                  )
        )
        (part 0 4)
        (part 5 7)
        (part 8 10)


{-| Howard Hinnant's `days_from_civil`: proleptic Gregorian date to days
since 1970-01-01.
-}
daysFromCivil : Int -> Int -> Int -> Int
daysFromCivil y0 m d =
    let
        y : Int
        y =
            if m <= 2 then
                y0 - 1

            else
                y0

        era : Int
        era =
            (if y >= 0 then
                y

             else
                y - 399
            )
                // 400

        yoe : Int
        yoe =
            y - era * 400

        mp : Int
        mp =
            modBy 12 (m + 9)

        doy : Int
        doy =
            (153 * mp + 2) // 5 + d - 1

        doe : Int
        doe =
            yoe * 365 + yoe // 4 - yoe // 100 + doy
    in
    era * 146097 + doe - 719468
