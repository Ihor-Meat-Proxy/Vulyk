
# RemoteIssue


## Properties

Name | Type
------------ | -------------
`external_id` | string
`external_key` | string
`raw` | any
`url` | string

## Example

```typescript
import type { RemoteIssue } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "external_id": null,
  "external_key": null,
  "raw": null,
  "url": null,
} satisfies RemoteIssue

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as RemoteIssue
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


