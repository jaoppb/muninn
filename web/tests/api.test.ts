import { describe, expect, expectTypeOf, it } from "vitest";
import {
  createApi,
  type ErrorCode,
  ifMatch,
  type Outcome,
  type Schemas,
} from "../src/api/client.ts";

const origin = "https://muninn.test";
const status = {
  ok: 200,
  notFound: 404,
  conflict: 409,
  unprocessable: 422,
  serverError: 500,
  badGateway: 502,
} as const;

// A server that gives every request the same answer and remembers what it was asked.
function answering(body: string, code: number = status.ok) {
  const requests: Request[] = [];
  const api = createApi({
    origin,
    fetch: (request) => {
      requests.push(request);
      return Promise.resolve(new Response(body, { status: code }));
    },
  });
  return { api, requests };
}

const session = JSON.stringify({
  user: { id: "1", email: "a@b.c", locale: "en", version: 1 },
  csrfToken: "token",
});
const credentials = { email: "a@b.c", password: "correct horse battery" };

describe("an answered request", () => {
  it("gives the data typed by the document", async () => {
    const { api, requests } = answering(session);

    const outcome = await api.send((http) => http.GET("/sessions/current"));

    expectTypeOf(outcome).toEqualTypeOf<Outcome<Schemas["SessionResource"]>>();
    expect(outcome).toEqual({ ok: true, data: JSON.parse(session) });
    expect(requests[0]?.url).toBe(`${origin}/api/v1/sessions/current`);
    expect(requests[0]?.credentials).toBe("same-origin");
  });

  it("sends a path with a parameter below the API base", async () => {
    const { api, requests } = answering(session);

    await api.send((http) =>
      http.PUT("/accounts/{id}/archived", {
        params: { path: { id: "7" }, header: ifMatch(1) },
      }),
    );

    expect(requests[0]?.url).toBe(`${origin}/api/v1/accounts/7/archived`);
    expect(requests[0]?.headers.get("If-Match")).toBe('"1"');
  });

  it("turns an API error into its status, code and parameters", async () => {
    const { api } = answering(
      '{"code":"invalid_email","params":{"field":"email"}}',
      status.unprocessable,
    );

    const outcome = await api.send((http) => http.POST("/sessions", { body: credentials }));

    expect(outcome).toEqual({
      ok: false,
      failure: {
        kind: "api",
        status: status.unprocessable,
        code: "invalid_email",
        params: { field: "email" },
      },
    });
  });

  it("keeps an error code the document does not list", async () => {
    const { api } = answering('{"code":"brand_new","params":{}}', status.conflict);

    const outcome = await api.send((http) => http.GET("/health/ready"));

    expect(outcome).toMatchObject({ ok: false, failure: { code: "brand_new" } });
    expectTypeOf<"unavailable">().toExtend<ErrorCode>();
    expectTypeOf<Schemas["ErrorCode"]>().not.toEqualTypeOf<string>();
  });
});

describe("a request without a usable answer", () => {
  it.each([
    ["an HTML error page", "<html></html>", status.badGateway],
    ["an HTML page on success", "<html></html>", status.ok],
    ["an error without parameters", '{"code":"not_found"}', status.notFound],
    ["an empty error", "", status.serverError],
  ])("is invalid for %s", async (_name, body, code) => {
    const { api } = answering(body, code);

    const outcome = await api.send((http) => http.GET("/health/ready"));

    expect(outcome).toEqual({ ok: false, failure: { kind: "invalid" } });
  });

  it("is unreachable when the server cannot be reached", async () => {
    const api = createApi({ origin, fetch: () => Promise.reject(new TypeError("offline")) });

    const outcome = await api.send((http) => http.GET("/health/live"));

    expect(outcome).toEqual({ ok: false, failure: { kind: "unreachable" } });
  });
});

describe("the CSRF token", () => {
  it("goes with a state-changing request, which is declared JSON without a body", async () => {
    const { api, requests } = answering(session);
    api.setCsrfToken("token");

    await api.send((http) => http.POST("/sessions/current/sign-out"));

    expect(requests[0]?.headers.get("X-CSRF-Token")).toBe("token");
    expect(requests[0]?.headers.get("Content-Type")).toBe("application/json");
  });

  it.each(["PUT", "PATCH", "DELETE"])("goes with a %s without a body too", async (method) => {
    const { api, requests } = answering(session);
    api.setCsrfToken("token");

    // The API has no such route yet, so the client is called past its types.
    await api.send((http) => http.request(method as never, "/sessions/current" as never));

    expect(requests[0]?.method).toBe(method);
    expect(requests[0]?.headers.get("X-CSRF-Token")).toBe("token");
    expect(requests[0]?.headers.get("Content-Type")).toBe("application/json");
  });

  it("stays off a request that reads", async () => {
    const { api, requests } = answering(session);
    api.setCsrfToken("token");

    await api.send((http) => http.GET("/sessions/current"));

    expect(requests[0]?.headers.has("X-CSRF-Token")).toBe(false);
  });

  it("is no longer sent once forgotten", async () => {
    const { api, requests } = answering(session);
    api.setCsrfToken("token");
    api.setCsrfToken(null);

    await api.send((http) => http.POST("/sessions", { body: credentials }));

    expect(requests[0]?.headers.has("X-CSRF-Token")).toBe(false);
  });
});

describe("a refusal the app acts on", () => {
  it("carries the seconds a throttled request has to wait", async () => {
    const api = createApi({
      origin,
      fetch: () =>
        Promise.resolve(
          new Response('{"code":"too_many_requests","params":{}}', {
            status: 429,
            headers: { "Retry-After": "30" },
          }),
        ),
    });

    const outcome = await api.send((http) => http.GET("/sessions/current"));

    expect(outcome).toMatchObject({ ok: false, failure: { retryAfter: 30 } });
  });

  it("tells the listener when there is no live session", async () => {
    const { api } = answering('{"code":"unauthenticated","params":{}}', 401);
    let lost = 0;
    api.onSessionLost(() => {
      lost += 1;
    });

    await api.send((http) => http.GET("/sessions/current"));

    expect(lost).toBe(1);
  });
});
