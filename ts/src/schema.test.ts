import { Exit, Schema } from "effect";
import { describe, expect, it } from "vitest";
import {
  AgentState,
  AttachmentOpenParams,
  CaptureStatus,
  ErrorCode,
  FileStatus,
  GatewayHost,
  HostTransport,
  Request,
  Response,
  Session,
} from "./schema.ts";

const decode = <S extends Schema.Decoder<unknown>>(schema: S, input: unknown) =>
  Schema.decodeUnknownSync(schema)(input);
const fails = (schema: Schema.Decoder<unknown>, input: unknown) =>
  Exit.isFailure(Schema.decodeUnknownExit(schema)(input));

describe("open string enums", () => {
  it("keep a known value", () => {
    expect(decode(HostTransport, "system")).toBe("system");
  });

  it("decode a value this build does not know as their fallback", () => {
    expect(decode(HostTransport, "tunnel")).toBe("unknown");
    expect(decode(ErrorCode, "NEW_ERROR")).toBe("UNKNOWN");
  });

  it("still reject a non-string", () => {
    expect(fails(HostTransport, 1)).toBe(true);
  });
});

describe("open tagged unions", () => {
  it("keep a known variant", () => {
    expect(decode(AgentState, { kind: "waiting", reason: "input" })).toEqual({
      kind: "waiting",
      reason: "input",
    });
  });

  it("decode an unknown or missing tag as the fallback, dropping its fields", () => {
    expect(decode(AgentState, { kind: "compacting", progress: 3 })).toEqual({ kind: "unknown" });
    expect(decode(AgentState, {})).toEqual({ kind: "unknown" });
    expect(decode(AgentState, "idle")).toEqual({ kind: "unknown" });
  });

  it("reject a known tag with bad fields", () => {
    expect(fails(AgentState, { kind: "waiting" })).toBe(true);
  });

  it("decode open fields inside a known variant", () => {
    expect(decode(AgentState, { kind: "waiting", reason: "approval" })).toEqual({
      kind: "waiting",
      reason: "unknown",
    });
  });
});

describe("externally tagged unions", () => {
  it("keep known units and variants", () => {
    expect(decode(CaptureStatus, "disabled")).toBe("disabled");
    expect(decode(CaptureStatus, { failed: "timeout" })).toEqual({ failed: "timeout" });
  });

  it("decode anything else as the fallback when open", () => {
    expect(decode(CaptureStatus, "partial")).toBe("unknown");
    expect(decode(CaptureStatus, { partial: "x" })).toBe("unknown");
  });

  it("still reject a known variant with bad fields", () => {
    expect(decode(FileStatus, { unreadable: { message: "denied" } })).toEqual({
      unreadable: { message: "denied" },
    });
    expect(fails(FileStatus, { unreadable: {} })).toBe(true);
  });
});

describe("missing fields", () => {
  const host = { id: "box", run: "user", transport: "system", status: { state: "ready" } };

  it("decode an Option as null", () => {
    expect(decode(GatewayHost, host)).toMatchObject({ icon: null, savedIcon: null });
  });

  it("decode a serde default as the default", () => {
    const session = decode(Session, {
      id: "s1",
      root: "/",
      attachments: 0,
      seq: 1,
      size: { cols: 80, rows: 24 },
      status: { state: "running" },
    });
    expect(session).toMatchObject({ lastActiveAt: 0, rootGone: false });
  });

  it("decode a skipped bool as false", () => {
    expect(decode(AttachmentOpenParams, { session: "s1", cols: 80, rows: 24 })).toMatchObject({
      readOnly: false,
      ignoreSize: false,
    });
  });

  it("reject a missing required field", () => {
    const { id: _, ...withoutId } = host;
    expect(fails(GatewayHost, withoutId)).toBe(true);
  });
});

describe("envelopes", () => {
  it("decode a result and an error response", () => {
    expect(decode(Response, { jsonrpc: "2.0", id: 1, result: null })).toEqual({
      jsonrpc: "2.0",
      id: 1,
      result: null,
    });
    const error = { code: -32601, message: "Method not found" };
    expect(decode(Response, { jsonrpc: "2.0", id: "a", error })).toMatchObject({ error });
  });

  it("reject a response with neither result nor error", () => {
    expect(fails(Response, { jsonrpc: "2.0", id: 1 })).toBe(true);
  });

  it("decode missing params as null", () => {
    expect(decode(Request, { jsonrpc: "2.0", id: 1, method: "hello" })).toMatchObject({
      params: null,
    });
  });

  it("reject integers outside their range", () => {
    expect(fails(AttachmentOpenParams, { session: "s1", cols: 70000, rows: 24 })).toBe(true);
    expect(fails(AttachmentOpenParams, { session: "s1", cols: 80.5, rows: 24 })).toBe(true);
  });
});
