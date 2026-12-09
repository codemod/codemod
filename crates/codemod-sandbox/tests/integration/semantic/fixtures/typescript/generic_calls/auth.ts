import { get, post } from "./http";

interface LoginResponse {
  token: string;
}

interface CommonResponse {
  ok: boolean;
}

export async function login(body: unknown) {
  const res = await post<LoginResponse>("/login", body);
  return res.token;
}

export async function check() {
  return !(await get<CommonResponse>("/check")).ok;
}
