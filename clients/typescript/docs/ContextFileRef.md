
# ContextFileRef


## Properties

Name | Type
------------ | -------------
`language` | string
`path` | string
`reason` | string
`score` | number

## Example

```typescript
import type { ContextFileRef } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "language": null,
  "path": null,
  "reason": null,
  "score": null,
} satisfies ContextFileRef

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as ContextFileRef
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


