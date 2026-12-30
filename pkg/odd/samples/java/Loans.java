package shop.loans;

import java.util.List;

/** Loans: "é" and {braces} in a remark. */
@RestController
@RequestMapping(path = LoansApi.BASE + "/loans", produces = "application/json")
@PreAuthorize("hasRole('CLERK')")
public class Loans extends Base<Loan> implements LoansApi {
    static final String ONE = "/{id}" + Paths.END;

    @GetMapping({"", ONE})
    @PreAuthorize("hasAnyRole('A', 'B')")
    public List<Loan> all(@RequestParam(name = "größe", required = false) int size) { return List.of(); }

    @RequestMapping(value = "/close/{id}", method = {RequestMethod.POST, RequestMethod.PUT})
    @Override
    public void close(@PathVariable long id) {
        String text = "a \" quote" + 'x' + """
            a block
            """;
        client.exchange(HttpMethod.GET, url + "/owners/" + id);
    }

    @Data
    public static class Loan { private String title; private String übergabe; @JsonIgnore private int count; public boolean isOpen() { return true; } public String getName() { return ""; } }

    record Order(@NotNull String größe, List<Map<String, Integer>> lines) {}
}
