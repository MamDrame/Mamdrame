import java.util.ArrayList;
import java.util.Locale;
import java.util.Set;
import java.util.concurrent.ConcurrentHashMap;
import java.util.concurrent.CountDownLatch;
import java.util.concurrent.Executors;
import java.util.concurrent.Future;
import java.util.concurrent.TimeUnit;

/** In-memory model of a unique account key. One JVM, no persistent storage. */
public final class Registration {
    private final Set<String> accounts = ConcurrentHashMap.newKeySet();

    // Product rule for this example: login keys ignore casing and outer whitespace.
    boolean register(String login) {
        String key = login.strip().toLowerCase(Locale.ROOT);
        if (key.isEmpty()) throw new IllegalArgumentException("Missing login");
        return accounts.add(key); // One atomic operation instead of contains() followed by add().
    }

    static void check(boolean condition, String message) {
        if (!condition) throw new AssertionError(message);
    }

    public static void main(String[] args) throws Exception {
        var service = new Registration();
        check(service.register(" Ada@example.org "), "Initial registration");
        check(!service.register("ada@example.org"), "Duplicate accepted");
        check(service.accounts.size() == 1, "Unexpected number of accounts");
        System.out.println("PASS sequential duplicate");

        var start = new CountDownLatch(1);
        var ready = new CountDownLatch(16);
        var attempts = new ArrayList<Future<Boolean>>();
        try (var pool = Executors.newVirtualThreadPerTaskExecutor()) {
            for (int i = 0; i < 16; i++) {
                attempts.add(pool.submit(() -> {
                    ready.countDown();
                    if (!start.await(5, TimeUnit.SECONDS)) throw new AssertionError("Start timeout");
                    return service.register("grace@example.org");
                }));
            }
            check(ready.await(5, TimeUnit.SECONDS), "Workers not ready");
            start.countDown();
            int successes = 0;
            for (var attempt : attempts) {
                if (attempt.get(5, TimeUnit.SECONDS)) successes++;
            }
            check(successes == 1 && service.accounts.size() == 2, "Uniqueness violated");
            System.out.println("PASS concurrent duplicate: 1 accepted, 15 rejected");
        }
    }
}
