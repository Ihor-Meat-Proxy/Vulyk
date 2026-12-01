
# FileChecksum


## Properties

Name | Type
------------ | -------------
`path` | string
`sha256` | string
`size_bytes` | number

## Example

```typescript
import type { FileChecksum } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "path": null,
  "sha256": null,
  "size_bytes": null,
} satisfies FileChecksum

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as FileChecksum
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


