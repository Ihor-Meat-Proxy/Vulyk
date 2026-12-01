
# ChatConfirmRequest


## Properties

Name | Type
------------ | -------------
`config_id` | string
`model` | string
`proposal` | [ChatProposal](ChatProposal.md)
`provider` | string

## Example

```typescript
import type { ChatConfirmRequest } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "config_id": null,
  "model": null,
  "proposal": null,
  "provider": null,
} satisfies ChatConfirmRequest

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as ChatConfirmRequest
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


