
import bindings.rust.lib_h;

import java.lang.foreign.Arena;

public class Main {

    public static void main(String[] args) {

        try (var arena = Arena.ofConfined()) {

            var p = lib_h.build_person(arena, arena.allocateFrom("Joe"));

            var hello = lib_h.hello(p);

            System.out.println(hello.getString(0));

        }
    }
}
