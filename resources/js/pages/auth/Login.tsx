import { Form } from '@inertiajs/react';
import FlashError from '../../components/FlashError';

export default function Login() {
    return (
        <div className="flex min-h-screen items-center justify-center bg-zinc-50 px-6 text-zinc-800">
            <Form
                action="/login"
                method="post"
                noValidate
                className="w-full max-w-sm space-y-4 rounded-lg bg-white p-6 shadow-sm"
            >
                {({ errors, processing }) => (
                    <>
                        <h1 className="text-lg font-semibold">Masuk ke Empatra POS</h1>

                        <FlashError />

                        <div className="space-y-1">
                            <label htmlFor="email" className="text-sm font-medium">
                                Email
                            </label>
                            <input
                                id="email"
                                name="email"
                                type="email"
                                autoComplete="username"
                                required
                                className="w-full rounded-md border border-zinc-300 px-3 py-2 text-sm"
                            />
                            {errors.email && <p className="text-sm text-red-600">{errors.email}</p>}
                        </div>

                        <div className="space-y-1">
                            <label htmlFor="password" className="text-sm font-medium">
                                Password
                            </label>
                            <input
                                id="password"
                                name="password"
                                type="password"
                                autoComplete="current-password"
                                required
                                className="w-full rounded-md border border-zinc-300 px-3 py-2 text-sm"
                            />
                            {errors.password && <p className="text-sm text-red-600">{errors.password}</p>}
                        </div>

                        <label className="flex items-center gap-2 text-sm">
                            <input name="remember" type="checkbox" value="true" />
                            Ingat saya
                        </label>

                        <button
                            type="submit"
                            disabled={processing}
                            className="w-full rounded-md bg-zinc-900 px-3 py-2 text-sm font-medium text-white disabled:opacity-50"
                        >
                            Masuk
                        </button>
                    </>
                )}
            </Form>
        </div>
    );
}
