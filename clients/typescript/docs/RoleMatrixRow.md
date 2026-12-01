
# RoleMatrixRow

Static matrix rows for docs / OpenAPI / admin UI.

## Properties

Name | Type
------------ | -------------
`display_name` | string
`permissions` | Array&lt;string&gt;
`role` | [ProjectRole](ProjectRole.md)

## Example

```typescript
import type { RoleMatrixRow } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "display_name": null,
  "permissions": null,
  "role": null,
} satisfies RoleMatrixRow

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as RoleMatrixRow
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


