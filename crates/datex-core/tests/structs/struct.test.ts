import dxb from "dxb-definition" with {
    type: "json",
};

import { parseAndPackStructure, type StructureDefinition } from "@unyt/speck";
import { diff } from "@opentf/obj-diff";

function resolvePath(
    object: Record<string, unknown>,
    path: (string | number)[],
): unknown {
    return path.reduce(
        (obj: any, key) => (obj && key in obj ? obj[key] : undefined),
        object,
    );
}

const BASE = new URL("./", import.meta.url);
const IGNORED_PATHS = [
    "body",
];

for await (const dirEntry of Deno.readDir(BASE)) {
    if (!dirEntry.isDirectory) continue;

    Deno.test(`struct: ${dirEntry.name}`, async () => {
        const binData = await Deno.readFile(
            new URL(`${dirEntry.name}/block.bin`, BASE),
        );
        const jsonData = JSON.parse(
            await Deno.readTextFile(
                new URL(`${dirEntry.name}/block.json`, BASE),
            ),
        );

        const parsed = parseAndPackStructure(
            dxb as StructureDefinition,
            binData,
        );
        const differences = diff(jsonData, parsed);

        const errors: string[] = [];

        for (const difference of differences) {
            const path = difference.p.join(".");
            const type =
                (["Missing field", "Additional", "Different value"] as const)[
                    difference.t
                ];
            if (IGNORED_PATHS.includes(path) || difference.v === null) continue;

            if (path.startsWith("routing_header.receivers_with_keys")) {
                const expectedReceiversWithKeys = resolvePath(jsonData, [
                    "routing_header",
                    "receivers_with_keys",
                ]) as { endpoint: string; key: number[] }[];

                const actualReceiversWithKeys = resolvePath(parsed, [
                    "routing_header",
                    "receivers_with_keys",
                ]) as { endpoint: string; key: string }[];

                console.log(
                    "expectedReceiversWithKeys",
                    expectedReceiversWithKeys,
                );
                for (const expected of expectedReceiversWithKeys) {
                    const actual = actualReceiversWithKeys.find(
                        (r) => r.endpoint === expected.endpoint,
                    );
                    if (!actual) {
                        errors.push(
                            `Missing receiver with endpoint '${expected.endpoint}'`,
                        );
                        continue;
                    }
                    const hexKey = expected.key.map((ba: number) =>
                        ba.toString(16).padStart(2, "0")
                    )
                        .join("");
                    if (actual.key !== hexKey) {
                        errors.push(
                            `Difference at 'routing_header.receivers_with_keys': Expected key '${hexKey}' for endpoint '${expected.endpoint}', found '${actual.key}'`,
                        );
                    }
                }
                continue;
            } else if (path.startsWith("routing_header.receivers_pointer_id")) {
                const expectedReceiversPointerId = resolvePath(jsonData, [
                    "routing_header",
                    "receivers_pointer_id",
                ]) as number[];

                const actualReceiversPointerId = resolvePath(parsed, [
                    "routing_header",
                    "receivers_pointer_id",
                ]) as string;

                const parsedKey = expectedReceiversPointerId.map((ba: number) =>
                    ba.toString(16).padStart(2, "0")
                );

                if (actualReceiversPointerId !== "$" + parsedKey.join("")) {
                    errors.push(
                        `Difference at 'routing_header.receivers_pointer_id': Expected key '${
                            parsedKey.join("")
                        }', found '${actualReceiversPointerId}'`,
                    );
                }
                continue;
            } else if (path.startsWith("signature")) {
                continue;
            }

            errors.push(
                `${type} at '${path}': Expected '${
                    resolvePath(jsonData, difference.p)
                }', found '${difference.v}'`,
            );
        }

        if (errors.length > 0) {
            throw new Error(errors.join("\n"));
        }
    });
}
