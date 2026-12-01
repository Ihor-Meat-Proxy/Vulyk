
# GenerateCasesRequest


## Properties

Name | Type
------------ | -------------
`config_id` | string
`count` | number
`persist` | boolean
`requirement_ids` | Array&lt;string&gt;
`requirements_text` | string
`suite_id` | string

## Example

```typescript
import type { GenerateCasesRequest } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "config_id": null,
  "count": null,
  "persist": null,
  "requirement_ids": null,
  "requirements_text": null,
  "suite_id": null,
} satisfies GenerateCasesRequest

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as GenerateCasesRequest
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


